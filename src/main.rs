#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use sha2::{Digest, Sha256};
use sysinfo::System;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 560.0])
            .with_min_inner_size([820.0, 500.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_title("into-loared"),
        ..Default::default()
    };

    eframe::run_native(
        "into-loared",
        options,
        Box::new(|cc| Ok(Box::new(LoaderApp::new(cc)))),
    )
}

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Dashboard,
    Modules,
    Profile,
}

struct LoaderApp {
    logged_in: bool,
    page: Page,
    username: String,
    password: String,
    show_password: bool,
    auth_error: Option<String>,
    launch_state: LaunchState,
    copied_hint: Option<(String, std::time::Instant)>,
    os_version: String,
    hwid: String,
}

#[derive(PartialEq, Clone, Copy)]
enum LaunchState {
    Idle,
    Launching,
    Running,
}

impl LoaderApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = Color32::from_rgb(20, 21, 24);
        visuals.panel_fill = Color32::from_rgb(20, 21, 24);
        visuals.override_text_color = Some(Color32::from_rgb(235, 236, 240));
        cc.egui_ctx.set_visuals(visuals);

        let os_name = System::name().unwrap_or_else(|| "Windows".into());
        let os_ver = System::os_version().unwrap_or_else(|| "11 Pro".into());
        let host = System::host_name().unwrap_or_else(|| "PC".into());
        let mut hasher = Sha256::new();
        hasher.update(format!("{os_name}:{os_ver}:{host}:into-loared"));
        let hash = hasher.finalize();
        let hwid = hash.iter().take(24).map(|b| format!("{b:02x}")).collect::<String>();

        Self {
            logged_in: false,
            page: Page::Dashboard,
            username: String::new(),
            password: String::new(),
            show_password: false,
            auth_error: None,
            launch_state: LaunchState::Idle,
            copied_hint: None,
            os_version: format!("{os_name} {os_ver}"),
            hwid,
        }
    }

    fn draw_title_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), 40.0),
            Sense::click_and_drag(),
        );
        if response.dragged() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        if self.logged_in {
            ui.painter().text(
                Pos2::new(rect.left() + 18.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                "into-loared",
                FontId::proportional(15.0),
                Color32::from_rgb(235, 236, 240),
            );
        }

        // Window controls: minimize & close
        let close_rect = Rect::from_center_size(Pos2::new(rect.right() - 22.0, rect.center().y), Vec2::splat(26.0));
        let min_rect = Rect::from_center_size(Pos2::new(rect.right() - 52.0, rect.center().y), Vec2::splat(26.0));

        let min_resp = ui.interact(min_rect, ui.id().with("min"), Sense::click());
        let close_resp = ui.interact(close_rect, ui.id().with("close"), Sense::click());

        let min_col = if min_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(160, 162, 170) };
        let close_col = if close_resp.hovered() { Color32::from_rgb(248, 113, 113) } else { Color32::from_rgb(160, 162, 170) };

        ui.painter().text(min_rect.center(), egui::Align2::CENTER_CENTER, "—", FontId::proportional(14.0), min_col);
        ui.painter().text(close_rect.center(), egui::Align2::CENTER_CENTER, "×", FontId::proportional(18.0), close_col);

        if min_resp.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if close_resp.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn draw_sign_in(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let total = ui.available_rect_before_wrap();
        // Right side dot-matrix planet background
        let center = Pos2::new(total.left() + total.width() * 0.72, total.center().y + 10.0);
        let painter = ui.painter();
        let radius = 128.0_f32;
        for y_step in -18..=18 {
            for x_step in -18..=18 {
                let dx = x_step as f32 * 8.0;
                let dy = y_step as f32 * 8.0;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= radius {
                    let shade = (1.0 - dist / radius).clamp(0.15, 0.9);
                    let light = ((dx * -0.4 + dy * -0.6) / radius).clamp(-0.4, 0.6);
                    let alpha = ((shade * 0.45 + light * 0.4) * 255.0).clamp(18.0, 170.0) as u8;
                    painter.circle_filled(
                        Pos2::new(center.x + dx, center.y + dy),
                        1.7,
                        Color32::from_rgba_unmultiplied(190, 194, 205, alpha),
                    );
                }
            }
        }
        // Subtle tilted rings
        for r_idx in 0..4 {
            let rx = radius * (1.42 + r_idx as f32 * 0.08);
            let ry = radius * (0.28 + r_idx as f32 * 0.02);
            let steps = 90;
            for i in 0..steps {
                let t = (i as f32 / steps as f32) * std::f32::consts::TAU;
                let x = t.cos() * rx;
                let y = t.sin() * ry;
                let rot = -0.35_f32;
                let px = center.x + x * rot.cos() - y * rot.sin();
                let py = center.y + x * rot.sin() + y * rot.cos();
                painter.circle_filled(
                    Pos2::new(px, py),
                    1.0,
                    Color32::from_rgba_unmultiplied(210, 214, 224, 90),
                );
            }
        }

        // Left side form
        let form_rect = Rect::from_min_size(
            Pos2::new(total.left() + 64.0, total.top() + 88.0),
            Vec2::new(300.0, 360.0),
        );
        ui.allocate_ui_at_rect(form_rect, |ui| {
            ui.label(RichText::new("Sign in").size(28.0).strong().color(Color32::WHITE));
            ui.add_space(28.0);

            ui.label(RichText::new("Username").size(12.0).color(Color32::from_rgb(175, 178, 186)));
            ui.add_space(6.0);
            let user_input = egui::TextEdit::singleline(&mut self.username)
                .hint_text("Enter your username")
                .margin(Vec2::new(14.0, 11.0))
                .desired_width(f32::INFINITY);
            ui.add(user_input);

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Password").size(12.0).color(Color32::from_rgb(175, 178, 186)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Forgot password?").size(11.5).color(Color32::from_rgb(140, 144, 152)));
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let pass_edit = egui::TextEdit::singleline(&mut self.password)
                    .password(!self.show_password)
                    .hint_text("Enter your password")
                    .margin(Vec2::new(14.0, 11.0))
                    .desired_width(250.0);
                ui.add(pass_edit);
                let eye = if self.show_password { "◉" } else { "○" };
                if ui.button(eye).clicked() {
                    self.show_password = !self.show_password;
                }
            });

            if let Some(err) = &self.auth_error {
                ui.add_space(8.0);
                ui.label(RichText::new(err).size(11.5).color(Color32::from_rgb(248, 113, 113)));
            }

            ui.add_space(24.0);
            let btn = egui::Button::new(RichText::new("Sign in").size(14.0).strong().color(Color32::WHITE))
                .fill(Color32::from_rgb(14, 15, 18))
                .stroke(Stroke::new(1.0, Color32::from_rgb(65, 68, 76)))
                .corner_radius(CornerRadius::same(22))
                .min_size(Vec2::new(ui.available_width(), 44.0));
            if ui.add(btn).clicked() {
                if self.username.trim().is_empty() {
                    self.username = "User".into();
                }
                self.auth_error = None;
                self.logged_in = true;
            }

            ui.add_space(18.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Don't have an account?").size(11.5).color(Color32::from_rgb(140, 144, 152)));
                ui.label(RichText::new("Sign up").size(11.5).underline().color(Color32::from_rgb(210, 212, 220)));
            });
        });

        let _ = ctx;
    }

    fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(14.0);
            ui.label(RichText::new("◉").size(22.0).color(Color32::WHITE));
            ui.add_space(28.0);

            for (page, icon, tooltip) in [
                (Page::Dashboard, "⊞", "Dashboard"),
                (Page::Modules, "▭", "Modules"),
            ] {
                let active = self.page == page;
                let fill = if active { Color32::from_rgb(240, 240, 245) } else { Color32::TRANSPARENT };
                let fg = if active { Color32::from_rgb(18, 19, 22) } else { Color32::from_rgb(155, 158, 166) };
                let btn = egui::Button::new(RichText::new(icon).size(18.0).color(fg))
                    .fill(fill)
                    .corner_radius(CornerRadius::same(12))
                    .min_size(Vec2::splat(38.0));
                if ui.add(btn).on_hover_text(tooltip).clicked() {
                    self.page = page;
                }
                ui.add_space(10.0);
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(16.0);
                let active = self.page == Page::Profile;
                let fill = if active { Color32::from_rgb(240, 240, 245) } else { Color32::from_rgb(44, 46, 52) };
                let fg = if active { Color32::from_rgb(18, 19, 22) } else { Color32::from_rgb(220, 222, 230) };
                let btn = egui::Button::new(RichText::new("●").size(16.0).color(fg))
                    .fill(fill)
                    .corner_radius(CornerRadius::same(20))
                    .min_size(Vec2::splat(36.0));
                if ui.add(btn).on_hover_text("Profile").clicked() {
                    self.page = Page::Profile;
                }
            });
        });
    }

    fn draw_dashboard(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("⚙").size(22.0).color(Color32::from_rgb(218, 200, 120)));
            ui.add_space(4.0);
            ui.label(RichText::new("Workspace").size(24.0).strong().color(Color32::WHITE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new("Демо").size(12.0).color(Color32::from_rgb(155, 158, 166)));
            });
        });
        ui.add_space(18.0);

        ui.columns(3, |cols| {
            // Left 2 columns merged visually by layout
            cols[0].vertical(|ui| {
                card(ui, "Время работы", "37ч 40м");
                ui.add_space(12.0);
                card(ui, "Эффективность", "K/D  2.45");
            });
            cols[1].vertical(|ui| {
                card(ui, "Запуски", "348");
                ui.add_space(12.0);
                card(ui, "Доля успеха", "71%");
            });
            cols[2].vertical(|ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(30, 31, 36))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(48, 50, 58)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(16.0)
                    .show(ui, |ui| {
                        ui.label(RichText::new("Новости").size(14.0).strong().color(Color32::WHITE));
                        ui.add_space(12.0);
                        for (tag, title) in [
                            ("Обновление", "Интерфейс"),
                            ("Исправление", "Авторизация"),
                            ("Новости", "Меню профиля"),
                        ] {
                            ui.label(RichText::new(tag).size(11.0).color(Color32::from_rgb(145, 148, 156)));
                            ui.label(RichText::new(title).size(14.0).strong().color(Color32::from_rgb(235, 236, 240)));
                            ui.add_space(12.0);
                        }
                    });
            });
        });

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("∞ Lifetime").size(13.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new("Role / User").size(11.0).color(Color32::from_rgb(145, 148, 156)));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = match self.launch_state {
                        LaunchState::Idle => "Launch",
                        LaunchState::Launching => "Starting...",
                        LaunchState::Running => "Running",
                    };
                    let btn = egui::Button::new(RichText::new(label).size(13.5).strong().color(Color32::WHITE))
                        .fill(Color32::from_rgb(18, 19, 22))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(95, 98, 110)))
                        .corner_radius(CornerRadius::same(22))
                        .min_size(Vec2::new(160.0, 42.0));
                    if ui.add(btn).clicked() {
                        self.launch_state = match self.launch_state {
                            LaunchState::Idle => LaunchState::Running,
                            LaunchState::Launching => LaunchState::Idle,
                            LaunchState::Running => LaunchState::Idle,
                        };
                    }
                });
            });
        });
    }

    fn draw_modules(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.label(RichText::new("Modules").size(24.0).strong().color(Color32::WHITE));
        ui.add_space(16.0);
        for (name, desc, ver) in [
            ("App Launcher", "Запуск программ и профилей в 1 клик", "v1.0.0"),
            ("System Monitor", "CPU, RAM, температура и сеть в трее", "v0.4.2"),
            ("Script Runner", "Запуск PowerShell / Python / .exe скриптов", "v0.2.1"),
        ] {
            egui::Frame::new()
                .fill(Color32::from_rgb(30, 31, 36))
                .stroke(Stroke::new(1.0, Color32::from_rgb(48, 50, 58)))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(name).size(15.0).strong().color(Color32::WHITE));
                            ui.label(RichText::new(desc).size(12.0).color(Color32::from_rgb(150, 154, 162)));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(ver).size(11.5).color(Color32::from_rgb(140, 144, 152)));
                        });
                    });
                });
            ui.add_space(10.0);
        }
    }

    fn draw_profile(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.add_space(12.0);
        ui.label(RichText::new("Profile").size(24.0).strong().color(Color32::WHITE));
        ui.add_space(18.0);

        egui::Frame::new()
            .fill(Color32::from_rgb(30, 31, 36))
            .stroke(Stroke::new(1.0, Color32::from_rgb(48, 50, 58)))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(22.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(58.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 29.0, Color32::from_rgb(46, 48, 56));
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "●", FontId::proportional(24.0), Color32::from_rgb(200, 204, 212));
                    ui.add_space(10.0);
                    let display_name = if self.username.is_empty() { "Account 1" } else { self.username.as_str() };
                    ui.label(RichText::new(display_name).size(18.0).strong().color(Color32::WHITE));
                });

                ui.add_space(18.0);
                let user_val = if self.username.is_empty() { "1".to_string() } else { self.username.clone() };
                for (label, value, copyable) in [
                    ("Username", user_val, true),
                    ("UID", "1".to_string(), true),
                    ("Windows Version", self.os_version.clone(), false),
                    ("HWID", self.hwid.clone(), true),
                ] {
                    ui.separator();
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(label).size(12.5).color(Color32::from_rgb(150, 154, 162)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if copyable && ui.small_button("⧉").on_hover_text("Copy").clicked() {
                                ctx.copy_text(value.clone());
                                self.copied_hint = Some((label.to_string(), std::time::Instant::now()));
                            }
                            ui.label(RichText::new(&value).size(12.5).color(Color32::from_rgb(232, 234, 240)));
                        });
                    });
                    ui.add_space(8.0);
                }

                if let Some((what, when)) = &self.copied_hint {
                    if when.elapsed().as_secs() < 2 {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("Copied {what}")).size(11.0).color(Color32::from_rgb(134, 239, 172)));
                    }
                }
            });
    }
}

fn card(ui: &mut egui::Ui, label: &str, value: &str) {
    egui::Frame::new()
        .fill(Color32::from_rgb(30, 31, 36))
        .stroke(Stroke::new(1.0, Color32::from_rgb(48, 50, 58)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(label).size(11.5).color(Color32::from_rgb(150, 154, 162)));
            ui.add_space(6.0);
            ui.label(RichText::new(value).size(22.0).strong().color(Color32::WHITE));
        });
}

impl eframe::App for LoaderApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let root_frame = egui::Frame::new()
            .fill(Color32::from_rgb(22, 23, 27))
            .stroke(Stroke::new(1.0, Color32::from_rgb(52, 54, 62)))
            .corner_radius(CornerRadius::same(16));

        egui::CentralPanel::default().frame(root_frame).show(ctx, |ui| {
            if !self.logged_in {
                self.draw_title_bar(ui, ctx);
                self.draw_sign_in(ui, ctx);
            } else {
                egui::SidePanel::left("sidebar")
                    .exact_width(60.0)
                    .resizable(false)
                    .frame(
                        egui::Frame::new()
                            .fill(Color32::from_rgb(27, 28, 33))
                            .corner_radius(CornerRadius { nw: 16, sw: 16, ne: 0, se: 0 }),
                    )
                    .show_inside(ui, |ui| {
                        self.draw_sidebar(ui);
                    });

                egui::CentralPanel::default()
                    .frame(egui::Frame::new().inner_margin(egui::Margin { left: 22, right: 22, top: 6, bottom: 18 }))
                    .show_inside(ui, |ui| {
                        self.draw_title_bar(ui, ctx);
                        ui.separator();
                        match self.page {
                            Page::Dashboard => self.draw_dashboard(ui),
                            Page::Modules => self.draw_modules(ui),
                            Page::Profile => self.draw_profile(ui, ctx),
                        }
                    });
            }
        });
    }
}
