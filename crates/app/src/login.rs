// SPDX-License-Identifier: AGPL-3.0-only
// SPDX-FileCopyrightText: 2026 OpenConstructionDesign Contributors

use std::io::Read;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

const USERS_URL: &str = "https://raw.githubusercontent.com/sonhp91/hungtri-users/main/users.json";
const MAX_BODY: u64 = 256 * 1024;

#[derive(serde::Deserialize)]
struct UserList {
    users: Vec<User>,
}

#[derive(serde::Deserialize)]
struct User {
    username: String,
    password: String,
}

#[derive(Debug)]
enum LoginError {
    InvalidCredentials,
    Unavailable,
}

fn verify(body: &str, username: &str, password: &str) -> Result<(), LoginError> {
    if username.is_empty() || password.is_empty() {
        return Err(LoginError::InvalidCredentials);
    }
    let list: UserList = serde_json::from_str(body).map_err(|_| LoginError::Unavailable)?;
    if list
        .users
        .iter()
        .any(|u| u.username == username && u.password == password)
    {
        Ok(())
    } else {
        Err(LoginError::InvalidCredentials)
    }
}

fn authenticate(username: &str, password: &str) -> Result<(), LoginError> {
    let tls = native_tls::TlsConnector::new().map_err(|_| LoginError::Unavailable)?;
    let agent = ureq::AgentBuilder::new()
        .tls_connector(std::sync::Arc::new(tls))
        .redirects(0)
        .timeout(Duration::from_secs(10))
        .https_only(true)
        .user_agent("HungTriDesign")
        .build();
    let response = agent
        .get(USERS_URL)
        .set("Cache-Control", "no-cache")
        .call()
        .map_err(|_| LoginError::Unavailable)?;
    let mut body = String::new();
    response
        .into_reader()
        .take(MAX_BODY + 1)
        .read_to_string(&mut body)
        .map_err(|_| LoginError::Unavailable)?;
    if body.len() as u64 > MAX_BODY {
        return Err(LoginError::Unavailable);
    }
    verify(&body, username, password)
}

#[derive(Default)]
pub struct Login {
    username: String,
    password: String,
    pending: Option<Receiver<Result<(), LoginError>>>,
    error: Option<LoginError>,
    authorized: bool,
}

impl Login {
    pub fn authorized(&self) -> bool {
        self.authorized
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(Ok(())) => {
                    self.authorized = true;
                    self.pending = None;
                    self.error = None;
                    ctx.request_repaint();
                    return;
                }
                Ok(Err(err)) => {
                    self.error = Some(err);
                    self.pending = None;
                }
                Err(TryRecvError::Disconnected) => {
                    self.error = Some(LoginError::Unavailable);
                    self.pending = None;
                }
                Err(TryRecvError::Empty) => {}
            }
        }

        ddc_ui::theme::install_fonts(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                ui.heading(ddc_app::tr("login.title", &[]));
                ui.add_space(16.0);
                ui.label(ddc_app::tr("login.warning", &[]));
                ui.add_space(12.0);
                ui.label(ddc_app::tr("login.username", &[]));
                ui.add_enabled(
                    self.pending.is_none(),
                    egui::TextEdit::singleline(&mut self.username).desired_width(280.0),
                );
                ui.label(ddc_app::tr("login.password", &[]));
                let password = ui.add_enabled(
                    self.pending.is_none(),
                    egui::TextEdit::singleline(&mut self.password)
                        .password(true)
                        .desired_width(280.0),
                );
                ui.add_space(12.0);
                let submit = ui
                    .add_enabled(
                        self.pending.is_none(),
                        egui::Button::new(ddc_app::tr("login.submit", &[])),
                    )
                    .clicked()
                    || (password.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                if submit && self.pending.is_none() {
                    let username = self.username.clone();
                    let password = std::mem::take(&mut self.password);
                    let (tx, rx) = mpsc::channel();
                    let wake = ctx.clone();
                    self.error = None;
                    self.pending = Some(rx);
                    std::thread::spawn(move || {
                        let _ = tx.send(authenticate(&username, &password));
                        wake.request_repaint();
                    });
                }
                if self.pending.is_some() {
                    ui.spinner();
                    ui.label(ddc_app::tr("login.checking", &[]));
                }
                if let Some(error) = &self.error {
                    let key = match error {
                        LoginError::InvalidCredentials => "login.invalid",
                        LoginError::Unavailable => "login.unavailable",
                    };
                    ui.colored_label(egui::Color32::RED, ddc_app::tr(key, &[]));
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_exact_nonempty_credentials() {
        let body = r#"{"users":[{"username":"example","password":"not-a-secret"}]}"#;
        assert!(verify(body, "example", "not-a-secret").is_ok());
        assert!(matches!(
            verify(body, "example", "wrong"),
            Err(LoginError::InvalidCredentials)
        ));
        assert!(matches!(
            verify(body, "", ""),
            Err(LoginError::InvalidCredentials)
        ));
    }

    #[test]
    fn rejects_invalid_account_files() {
        assert!(matches!(
            verify("not json", "example", "x"),
            Err(LoginError::Unavailable)
        ));
        assert!(matches!(
            verify(r#"{"users":[{"username":"example"}]}"#, "example", "x"),
            Err(LoginError::Unavailable)
        ));
    }

    #[test]
    fn successful_login_unblocks_the_editor() {
        let (tx, rx) = mpsc::channel();
        tx.send(Ok(())).unwrap();
        let mut login = Login {
            pending: Some(rx),
            ..Login::default()
        };
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| login.show(ctx));
        assert!(login.authorized());
        assert!(login.pending.is_none());
    }
}
