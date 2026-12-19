//! Parley SQL's start screen (R-SQL-105, D64, D67) on [`connect`]'s: the saved connections with their favourites and
//! quick connect.

use egui::{CentralPanel, Ui};
use parley_ui_egui::connect;

use super::{ParleySqlUi, SqlConnection};

/// The start screen's words: saved connections.
const CONNECTIONS: connect::Words = connect::Words {
    id: "sql-start",
    heading: "Connect to IBM i",
    none: "No connections yet.",
    new: "New connection…",
    all: "All connections",
    find: "Find a connection",
    no_match: "No saved connection matches.",
    port: false,
};

impl ParleySqlUi {
    pub(super) fn start_screen(&mut self, ui: &mut Ui) {
        CentralPanel::default().show(ui, |ui| {
            let saved: Vec<connect::Saved> =
                self.connections.iter().map(SqlConnection::saved).collect();
            let lists = connect::Lists {
                saved: &saved,
                groups: None,
                all_open: self.settings.all_connections_open,
                last_error: None,
            };
            if let Some(choice) = self.start.show(ui, CONNECTIONS, lists) {
                self.chosen(choice);
            }
        });
    }

    /// Does what was chosen on the start screen.
    fn chosen(&mut self, choice: connect::Choice) {
        match choice {
            connect::Choice::Connect(i) => self.connect(i),
            connect::Choice::Edit(i) => self.open_editor(Some(i)),
            connect::Choice::New => self.open_editor(None),
            connect::Choice::Favourite(i) => {
                if let Some(connection) = self.connections.get_mut(i) {
                    connection.favourite = !connection.favourite;
                }
            }
            connect::Choice::Quick(quick) => self.open(named_by_host(SqlConnection {
                host: quick.host,
                tls: quick.tls,
                ..SqlConnection::default()
            })),
            connect::Choice::AllOpen(open) => self.settings.all_connections_open = open,
            // Parley SQL has no groups.
            connect::Choice::StartGroup(_)
            | connect::Choice::FavouriteGroup(_)
            | connect::Choice::EditGroup(_) => {}
        }
    }
}

/// A connection not saved, named by its host for the title, its history and its scripts.
fn named_by_host(mut connection: SqlConnection) -> SqlConnection {
    connection.name = connection.host.trim().to_owned();
    connection
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::settings::Settings;

    fn connection(name: &str, host: &str) -> SqlConnection {
        SqlConnection {
            name: name.to_owned(),
            host: host.to_owned(),
            ..SqlConnection::default()
        }
    }

    fn start(connections: Vec<SqlConnection>, settings: Settings) -> Harness<'static, ParleySqlUi> {
        let mut app = ParleySqlUi::new(connections);
        app.set_settings(settings);
        Harness::builder()
            .with_size(egui::vec2(1100.0, 800.0))
            .with_max_steps(16)
            .build_ui_state(|ui, app: &mut ParleySqlUi| app.ui(ui), app)
    }

    #[test]
    fn the_star_makes_a_favourite_and_all_connections_folds_once_something_is_above_it_r_sql_105() {
        let mut h = start(
            vec![
                connection("Alpha", "a.lan"),
                connection("Beta æøå", "b.lan"),
            ],
            Settings::default(),
        );
        h.run_steps(2);
        h.get_by_label("Alpha");
        assert!(h.query_by_label("FAVOURITES").is_none(), "none to list");
        assert!(h.query_by_label("RECENT").is_none(), "no recent list (D67)");
        assert!(
            !h.state().settings.all_connections_open,
            "open with nothing above it"
        );
        h.get_all_by_label(connect::list::ADD_FAVOURITE)
            .nth(1)
            .expect("Beta's star")
            .click();
        h.run_steps(2);
        assert!(h.state().connections[1].favourite);
        h.get_by_label("FAVOURITES");
        assert!(
            h.query_by_label("Alpha").is_none(),
            "folded under a favourite"
        );
        h.get_by_label("ALL CONNECTIONS (2)").click();
        h.run_steps(2);
        assert!(h.state().settings.all_connections_open, "kept as left");
        h.get_by_label("Alpha");
        assert!(h.query_by_label("Session groups…").is_none(), "no groups");
    }

    #[test]
    fn quick_connect_takes_no_port_r_sql_105() {
        let mut h = start(Vec::new(), Settings::default());
        h.run_steps(2);
        h.get_by_label(connect::QUICK_HOST).focus();
        h.run();
        h.event(egui::Event::Text("prod.lan:8471".into()));
        h.run();
        h.get_by_label("Connect").click();
        h.run_steps(2);
        assert!(h.state().window.is_none());
        h.get_by_label("Name the host without a port: Parley SQL finds the port itself.");
    }
}
