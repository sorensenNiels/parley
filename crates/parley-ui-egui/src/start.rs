//! Parley's start screen (R-UI-40..42, D64, D67) on [`connect`]'s: the saved sessions with their favourites, the
//! session groups and quick connect.

use parley_core::SessionConfig;
use parley_core::session::TLS_PORT;

use crate::menu::Action;
use crate::profile::Profile;
use crate::{ParleyUi, connect};

/// Telnet's own port, for a quick connect without TLS.
const TELNET_PORT: u16 = 23;

impl ParleyUi {
    /// The start screen; what it asks goes to `actions`, or opens a dialog.
    pub(crate) fn start_screen(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let saved: Vec<connect::Saved> =
            self.profiles.iter().map(connect::Saved::session).collect();
        let groups: Vec<connect::Group> = self
            .settings
            .session_groups
            .iter()
            .map(|g| connect::Group {
                name: g.name.clone(),
                sessions: g.sessions.join(", "),
                favourite: g.favourite,
            })
            .collect();
        let lists = connect::Lists {
            saved: &saved,
            groups: Some(&groups),
            all_open: self.settings.all_sessions_open,
            last_error: self.closed.as_deref(),
        };
        let Some(choice) = self.start.show(ui, connect::SESSIONS, lists) else {
            return;
        };
        match choice {
            connect::Choice::Connect(i) => actions.push(Action::Connect(i)),
            connect::Choice::Edit(i) => self.open_editor(Some(i)),
            connect::Choice::New => actions.push(Action::NewSession),
            connect::Choice::Favourite(i) => {
                if let Some(profile) = self.profiles.get_mut(i) {
                    profile.favourite = !profile.favourite;
                }
            }
            connect::Choice::FavouriteGroup(g) => {
                if let Some(group) = self.settings.session_groups.get_mut(g) {
                    group.favourite = !group.favourite;
                }
            }
            connect::Choice::Quick(quick) => self.pending = Some(quick_profile(&quick)),
            connect::Choice::AllOpen(open) => self.settings.all_sessions_open = open,
            connect::Choice::StartGroup(g) => actions.push(Action::StartGroup(g)),
            connect::Choice::EditGroup(g) => self.open_groups(g),
        }
    }
}

/// A session's line: `host:port · TLS`.
fn address(config: &SessionConfig) -> String {
    connect::address(&config.host, Some(config.port), config.tls)
}

/// An unsaved session, named by its address for its tab and the window's title (R-UI-41).
fn named_by_address(mut profile: Profile) -> Profile {
    profile.name = address(&profile.config);
    profile
}

/// Quick connect's session: the default settings on its host, TLS's port or telnet's unless one was typed (R-UI-41).
fn quick_profile(quick: &connect::Quick) -> Profile {
    let default = if quick.tls { TLS_PORT } else { TELNET_PORT };
    named_by_address(Profile {
        config: SessionConfig {
            host: quick.host.clone(),
            port: quick.port.unwrap_or(default),
            tls: quick.tls,
            ..Profile::default().config
        },
        ..Profile::default()
    })
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::connect::list;
    use crate::test_support::profile;

    fn quick(host: &str, port: Option<u16>, tls: bool) -> Profile {
        quick_profile(&connect::Quick {
            host: host.to_owned(),
            port,
            tls,
        })
    }

    #[test]
    fn quick_connect_takes_tls_or_telnet_port_and_is_named_by_its_address_r_ui_41() {
        let tls = quick("prod.lan", None, true);
        assert_eq!((tls.config.port, tls.config.tls), (TLS_PORT, true));
        assert_eq!(tls.name, "prod.lan:992  ·  TLS");
        let telnet = quick("æøå.dk", None, false);
        assert_eq!(telnet.config.port, TELNET_PORT);
        assert_eq!(quick("prod.lan", Some(2323), false).config.port, 2323);
    }

    /// Parley on its start screen with `profiles` and `settings`, quick connect beside the list.
    fn start(
        profiles: Vec<Profile>,
        settings: crate::settings::Settings,
    ) -> Harness<'static, ParleyUi> {
        let mut app = ParleyUi::new(profiles);
        app.set_settings(settings);
        Harness::builder()
            .with_size(egui::vec2(1100.0, 800.0))
            .with_max_steps(16)
            .build_ui_state(|ui, app: &mut ParleyUi| app.ui(ui), app)
    }

    fn open_all() -> crate::settings::Settings {
        crate::settings::Settings {
            all_sessions_open: true,
            ..crate::settings::Settings::default()
        }
    }

    #[test]
    fn the_star_makes_a_session_a_favourite_listed_first_and_back_r_ui_40() {
        let mut h = start(
            vec![profile("Alpha", "a.lan"), profile("Beta æøå", "b.lan")],
            open_all(),
        );
        h.run_steps(2);
        assert!(h.query_by_label("FAVOURITES").is_none());
        h.get_all_by_label(list::ADD_FAVOURITE)
            .nth(1)
            .expect("Beta's star")
            .click();
        h.run_steps(2);
        let favourites: Vec<bool> = h.state().profiles.iter().map(|p| p.favourite).collect();
        assert_eq!(favourites, [false, true]);
        h.get_by_label("FAVOURITES");
        assert_eq!(
            h.get_all_by_label("Beta æøå").count(),
            2,
            "a favourite is listed under All sessions too"
        );
        h.get_all_by_label(list::REMOVE_FAVOURITE)
            .next()
            .expect("Beta's star")
            .click();
        h.run_steps(2);
        assert!(!h.state().profiles[1].favourite);
        assert!(h.query_by_label("FAVOURITES").is_none());
    }

    #[test]
    fn all_sessions_is_open_with_nothing_above_it_and_else_kept_as_left_r_ui_42() {
        let mut beta = profile("Beta", "b.lan");
        beta.favourite = true;
        let mut h = start(
            vec![profile("Alpha", "a.lan")],
            crate::settings::Settings::default(),
        );
        h.run_steps(2);
        h.get_by_label("Alpha");
        h.state_mut().profiles.push(beta);
        h.run_steps(2);
        assert!(
            h.query_by_label("Alpha").is_none(),
            "folded under a favourite"
        );
        h.get_by_label("ALL SESSIONS (2)").click();
        h.run_steps(2);
        h.get_by_label("Alpha");
        assert!(h.state().settings.all_sessions_open, "kept in the settings");
    }

    #[test]
    fn a_narrow_window_lists_favourites_then_all_sessions_then_quick_connect_r_ui_42() {
        let mut beta = profile("Beta", "b.lan");
        beta.favourite = true;
        let mut h = start(vec![profile("Alpha", "a.lan"), beta], open_all());
        // Parley's window as it first opens.
        h.set_size(egui::vec2(1000.0, 640.0));
        h.run_steps(3);
        let favourites = h.get_by_label("FAVOURITES").rect();
        let all = h.get_by_label("ALL SESSIONS (2)").rect();
        let quick = h.get_by_label("QUICK CONNECT").rect();
        assert!(favourites.bottom() <= all.top());
        assert!(h.get_by_label("Alpha").rect().bottom() <= quick.top());
        assert!(all.bottom() <= quick.top());
    }

    #[test]
    fn quick_connect_connects_unsaved_and_no_recent_list_is_kept_r_ui_41_d67() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a local port");
        let port = listener.local_addr().expect("its address").port();
        let mut h = start(Vec::new(), crate::settings::Settings::default());
        h.run_steps(2);
        h.get_by_label("Use TLS").click();
        h.get_by_label(connect::QUICK_HOST).focus();
        h.run();
        h.event(egui::Event::Text(format!("127.0.0.1:{port}")));
        h.run();
        h.get_by_label("Connect").click();
        h.run_steps(2);
        let (_stream, _) = listener.accept().expect("quick connect's connection");
        let name = format!("127.0.0.1:{port}");
        assert_eq!(
            h.state().current.as_ref().map(|p| p.name.as_str()),
            Some(name.as_str())
        );
        assert!(h.state().profiles.is_empty(), "not saved");

        h.state_mut().connection.take().expect("connected").close();
        h.run_steps(2);
        assert!(h.query_by_label("RECENT").is_none(), "no recent list (D67)");
        assert!(
            h.query_by_label(&name).is_none(),
            "the quick connect is not listed"
        );
        assert!(h.query_by_label("FAVOURITES").is_none(), "none to list");
    }

    #[test]
    fn the_search_has_the_keyboard_and_down_and_enter_connect_a_match_r_ui_42() {
        let mut h = start(
            vec![
                profile("Web one", "127.0.0.1"),
                profile("Database", "127.0.0.1"),
                profile("Web two", "127.0.0.1"),
                profile("Mail", "127.0.0.1"),
            ],
            crate::settings::Settings::default(),
        );
        h.run_steps(3);
        h.event(egui::Event::Text("web".into()));
        h.run_steps(2);
        h.get_by_label("Web one");
        assert!(h.query_by_label("Database").is_none(), "only the matches");
        h.key_press(egui::Key::ArrowDown);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        let current = h.state().current.as_ref().map(|p| p.name.clone());
        assert_eq!(current.as_deref(), Some("Web two"));
    }

    #[test]
    fn the_groups_are_listed_with_start_and_edit_r_ui_42() {
        let mut settings = open_all();
        settings.session_groups = vec![crate::groups::SessionGroup {
            name: "Morgen".into(),
            sessions: vec!["Alpha".into()],
            start_on_launch: false,
            favourite: false,
        }];
        let mut h = start(vec![profile("Alpha", "a.lan")], settings);
        h.run_steps(2);
        h.get_by_label("GROUPS (1)");
        h.get_by_label("Morgen");
        h.get_by_label("Start");
        h.get_by_label("Session groups…").click();
        h.run_steps(2);
        assert!(h.state().groups_dialog.is_some());
    }

    #[test]
    fn a_group_s_star_lists_it_first_under_favourites_and_under_groups_r_ui_49() {
        let mut alpha = profile("Alpha", "a.lan");
        alpha.favourite = true;
        let settings = crate::settings::Settings {
            session_groups: vec![crate::groups::SessionGroup {
                name: "Morgen".into(),
                sessions: vec!["Alpha".into(), "Beta æøå".into()],
                ..crate::groups::SessionGroup::default()
            }],
            ..crate::settings::Settings::default()
        };
        // All sessions is folded under the favourite, so the only empty star is the group's.
        let mut h = start(vec![alpha, profile("Beta æøå", "b.lan")], settings);
        h.run_steps(2);
        h.get_by_label(list::ADD_FAVOURITE).click();
        h.run_steps(2);
        assert!(h.state().settings.session_groups[0].favourite);
        let group = h.get_by_label("Group  ·  Alpha, Beta æøå").rect();
        assert!(h.get_by_label("FAVOURITES").rect().bottom() <= group.top());
        assert!(group.bottom() <= h.get_by_label("Alpha").rect().top());
        h.get_by_label("Alpha, Beta æøå");
        assert_eq!(h.get_all_by_label("Start").count(), 2);

        h.get_all_by_label(list::REMOVE_FAVOURITE)
            .next()
            .expect("the group's star")
            .click();
        h.run_steps(2);
        assert!(!h.state().settings.session_groups[0].favourite);
        assert_eq!(h.get_all_by_label("Morgen").count(), 1);
    }
}
