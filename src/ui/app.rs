use crate::ui::{request_builder, response, settings};
use eframe::egui::{self};
use reqwest::header::HeaderMap;
use rust_i18n::t;
use std::sync::mpsc::Receiver;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct AppSettings {
    pub language: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: String::from("en"),
        }
    }
}

impl AppSettings {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.storage
            .and_then(|storage| eframe::get_value(storage, "app_settings"))
            .unwrap_or_default()
    }
}

pub struct PostMan {
    pub adress: String,
    pub method: String,
    pub headermap: HeaderMap,
    pub header_key: String,
    pub header_value: String,
    pub new_header_value: String,
    pub header_message: String,
    pub body: String,
    pub settings: AppSettings,
    pub show_settings: bool,
    pub show_header_update: bool,
    pub current_header_key: Option<String>,
    pub runtime: tokio::runtime::Runtime,
    pub client: reqwest::Client,
    pub response: String,
    pub receiver: Option<Receiver<Result<String, String>>>,
}

impl PostMan {
    fn default(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            adress: String::from(""),
            method: String::from("GET"),
            headermap: HeaderMap::new(),
            header_key: String::from("User-Agent"),
            header_value: String::from("Zusteller/0.5.0"),
            new_header_value: String::from(""),
            header_message: String::from(""),
            body: String::from(""),
            settings: AppSettings::new(cc),
            show_settings: false,
            show_header_update: false,
            current_header_key: None,
            runtime: tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .worker_threads(2)
                .build()
                .expect("Error while creating a tokio::runtime"),
            client: reqwest::Client::new(),
            response: String::from(""),
            receiver: None,
        }
    }
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        PostMan::default(cc)
    }
}

impl eframe::App for PostMan {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "app_settings", &self.settings);
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        rust_i18n::set_locale(self.settings.language.as_str());
        egui::CentralPanel::default().show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button(t!("settings.title").to_string(), |ui| {
                    if ui
                        .add(
                            egui::Button::new(t!("settings.title").to_string())
                                .fill(egui::Color32::BLACK),
                        )
                        .clicked()
                    {
                        self.show_settings = true;
                    }
                });
            });

            request_builder::show_request_builder(ui, self);
            response::show_response(ui, self.response.clone());
            if self.show_settings {
                settings::show_settings_window(ui, self);
            }
        });
    }
}
