//! Interfaz gráfica multiplataforma del cliente de Input Redirection.
//!
//! La ventana se dibuja con egui (vía eframe/glow). El envío UDP se hace en su
//! propio hilo, como en el CLI, para no depender de la frecuencia de repintado.

use std::net::{Ipv4Addr, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use eframe::egui::{
    self, Align2, Color32, Context, FontId, Pos2, Rect, Sense, Stroke, TextEdit, Ui, Vec2,
    ViewportBuilder,
};
use eframe::App;

use ir3ds::discovery;
use ir3ds::egui_input;
use ir3ds::gamepad::{self, Layout};
use ir3ds::i18n::{Language, Strings};
use ir3ds::input::{Axis, InputState, Source, VirtualButton, AXIS_MAX};
use ir3ds::keyboard;
use ir3ds::protocol::{InputFrame, PACKET_SIZE, PORT, TOUCH_HEIGHT, TOUCH_WIDTH};
use ir3ds::sender::{self, Stats};

const DEFAULT_IP: &str = "192.168.1.50";
const DEFAULT_RATE: u32 = 60;
const AXIS_SCALE: f32 = AXIS_MAX as f32;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        // Un tamaño inicial contenido; en `update` se ajusta al monitor para
        // que quepa también en portátiles de 13".
        viewport: ViewportBuilder::default()
            .with_inner_size([1120.0, 720.0])
            .with_min_inner_size([640.0, 460.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ir3ds · Input Redirection · Por dmlan",
        options,
        Box::new(|_cc| Ok(Box::new(Ir3dsApp::new()))),
    )
}

struct Ir3dsApp {
    state: Arc<InputState>,
    gamepad_stop: Arc<AtomicBool>,
    sender_stop: Arc<AtomicBool>,
    sender: Option<JoinHandle<()>>,
    socket: Option<UdpSocket>,

    ip: String,
    port: u16,
    rate: u32,
    invert_y: bool,
    // Teclado global (sin foco). El hilo de rdev solo se lanza si se activa.
    global_keyboard: bool,
    global_keyboard_active: Arc<AtomicBool>,
    global_keyboard_started: bool,
    keyboard_error: Arc<Mutex<Option<String>>>,
    language: Language,
    strings: Strings,
    layout: Layout,
    layout_value: Arc<AtomicU8>,
    connected: bool,
    error: Option<String>,
    stats: Stats,

    // Buscador de 3DS en segundo plano.
    scanning: bool,
    scan_handle: Option<JoinHandle<Result<discovery::ScanResult, String>>>,
    discovered: Vec<Ipv4Addr>,
    notice: Option<String>,

    circle: (f32, f32),
    cstick: (f32, f32),
    touch_pos: (u16, u16),
    // El touch está activo mientras el puntero esté pulsado sobre la pantalla.
    dragging_touch: bool,

    // Evita que al escribir la IP se activen botones del 3DS.
    text_focused: bool,

    // Adaptación a pantallas pequeñas: la ventana se ajusta una vez al monitor
    // y, si hay poco alto, se reducen los controles sin cambiar la distribución.
    window_sized: bool,
    compact: bool,
}

impl Ir3dsApp {
    fn new() -> Self {
        let state = Arc::new(InputState::new((TOUCH_WIDTH / 2, TOUCH_HEIGHT / 2)));
        let gamepad_stop = Arc::new(AtomicBool::new(false));
        let layout_value = Arc::new(AtomicU8::new(Layout::Microsoft as u8));
        gamepad::spawn_with_layout(state.clone(), gamepad_stop.clone(), layout_value.clone());

        Self {
            state,
            gamepad_stop,
            sender_stop: Arc::new(AtomicBool::new(false)),
            sender: None,
            socket: None,
            ip: DEFAULT_IP.to_string(),
            port: PORT,
            rate: DEFAULT_RATE,
            invert_y: false,
            global_keyboard: false,
            global_keyboard_active: Arc::new(AtomicBool::new(false)),
            global_keyboard_started: false,
            keyboard_error: Arc::new(Mutex::new(None)),
            language: Language::Es,
            strings: Strings::get(Language::Es),
            layout: Layout::Microsoft,
            layout_value,
            connected: false,
            error: None,
            stats: Stats::default(),
            scanning: false,
            scan_handle: None,
            discovered: Vec::new(),
            notice: None,
            circle: (0.0, 0.0),
            cstick: (0.0, 0.0),
            touch_pos: (TOUCH_WIDTH / 2, TOUCH_HEIGHT / 2),
            dragging_touch: false,
            text_focused: false,
            window_sized: false,
            compact: false,
        }
    }

    fn connect(&mut self) {
        let target = format!("{}:{}", self.ip.trim(), self.port);
        // Antes de empezar a enviar, comprobamos que el destino responde.
        if let Err(err) = discovery::check_target(&self.ip, self.port) {
            self.error = Some(
                self.strings
                    .check_error
                    .replace("{target}", &target)
                    .replace("{err}", &err),
            );
            return;
        }
        let socket = match UdpSocket::bind("0.0.0.0:0").and_then(|socket| {
            socket.connect(target.as_str())?;
            Ok(socket)
        }) {
            Ok(socket) => socket,
            Err(err) => {
                self.error = Some(
                    self.strings
                        .connect_error
                        .replace("{target}", &target)
                        .replace("{err}", &err.to_string()),
                );
                return;
            }
        };
        socket
            .set_write_timeout(Some(Duration::from_millis(20)))
            .ok();

        let clone = match socket.try_clone() {
            Ok(clone) => clone,
            Err(err) => {
                self.error = Some(self.strings.clone_error.replace("{err}", &err.to_string()));
                return;
            }
        };

        self.stop_sender();
        self.sender_stop = Arc::new(AtomicBool::new(false));
        let (stats, handle) = sender::spawn(
            clone,
            self.state.clone(),
            self.rate,
            self.invert_y,
            false,
            self.sender_stop.clone(),
        );
        self.stats = stats;
        self.sender = Some(handle);
        self.socket = Some(socket);
        self.connected = true;
        self.error = None;
    }

    fn stop_sender(&mut self) {
        self.sender_stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.sender.take() {
            let _ = handle.join();
        }
    }

    fn disconnect(&mut self) {
        self.stop_sender();
        self.socket = None;
        self.connected = false;
        self.clear_inputs();
    }

    fn clear_inputs(&mut self) {
        self.state.clear_source(Source::Gui);
        self.state.clear_source(Source::Keyboard);
        self.state.set_touch(false);
        self.dragging_touch = false;
        self.circle = (0.0, 0.0);
        self.cstick = (0.0, 0.0);
        for axis in [Axis::CpadX, Axis::CpadY, Axis::CstickX, Axis::CstickY] {
            self.state.set_axis(Source::Gui, axis, 0);
        }
    }

    fn set_language(&mut self, language: Language) {
        self.language = language;
        self.strings = Strings::get(language);
    }

    /// Lanza el rastreo en un hilo para no congelar la ventana.
    fn start_scan(&mut self) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.discovered.clear();
        self.notice = Some(self.strings.scanning.to_string());
        let port = self.port;
        self.scan_handle = Some(thread::spawn(move || discovery::scan(port)));
    }

    /// Recoge el resultado del rastreo cuando el hilo termina.
    fn poll_scan(&mut self) {
        let finished = self
            .scan_handle
            .as_ref()
            .map(|handle| handle.is_finished())
            .unwrap_or(false);
        if !finished {
            return;
        }
        let handle = match self.scan_handle.take() {
            Some(handle) => handle,
            None => return,
        };
        self.scanning = false;
        let result = match handle.join() {
            Ok(result) => result,
            Err(_) => {
                self.notice = Some(
                    self.strings
                        .scan_error
                        .replace("{err}", "hilo interrumpido"),
                );
                return;
            }
        };
        match result {
            Ok(scan) if scan.candidates.is_empty() => {
                self.notice = Some(self.strings.scan_none.to_string());
            }
            Ok(scan) => {
                let ips: Vec<Ipv4Addr> = scan
                    .candidates
                    .iter()
                    .map(|candidate| candidate.ip)
                    .collect();
                let count = ips.len();
                self.ip = ips[0].to_string();
                self.discovered = ips;
                self.notice = Some(self.strings.scan_found.replace("{n}", &count.to_string()));
            }
            Err(err) => {
                self.notice = Some(self.strings.scan_error.replace("{err}", &err));
            }
        }
    }

    /// Activa o desactiva el teclado global sin reiniciar el programa. El hilo
    /// de escucha se crea solo la primera vez que se enciende la casilla.
    fn set_global_keyboard(&mut self, enabled: bool) {
        self.global_keyboard = enabled;
        self.state.clear_source(Source::Keyboard);
        if enabled {
            if !self.global_keyboard_started {
                keyboard::spawn_gated(
                    self.state.clone(),
                    self.global_keyboard_active.clone(),
                    self.keyboard_error.clone(),
                );
                self.global_keyboard_started = true;
            }
            // Si el campo de texto tiene el foco, seguimos ignorando teclas.
            self.global_keyboard_active
                .store(!self.text_focused, Ordering::Relaxed);
        } else {
            self.global_keyboard_active.store(false, Ordering::Relaxed);
        }
    }

    /// Cambia la disposición del mando en caliente. Limpiamos los botones del
    /// mando para que no quede pulsado un botón de la disposición anterior.
    fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        self.layout_value.store(layout as u8, Ordering::Relaxed);
        self.state.clear_source(Source::Gamepad);
        self.state.clear_source(Source::Gui);
        self.state.set_touch(false);
    }

    fn current_frame(&self) -> InputFrame {
        self.state.snapshot(self.invert_y)
    }

    /// Ajusta la ventana una sola vez al tamaño del monitor. Deja margen para
    /// la barra de título y la barra de tareas, y nunca la hace más grande que
    /// el tamaño cómodo de escritorio (1120×760).
    fn fit_window(&mut self, ctx: &Context) {
        if self.window_sized {
            return;
        }
        let Some(monitor) = ctx.input(|input| input.viewport().monitor_size) else {
            return;
        };
        let width = (monitor.x * 0.92).clamp(640.0, 1120.0);
        let height = (monitor.y * 0.88).clamp(460.0, 760.0);
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(width, height)));
        self.window_sized = true;
    }
}

impl Drop for Ir3dsApp {
    fn drop(&mut self) {
        self.stop_sender();
        self.gamepad_stop.store(true, Ordering::Relaxed);
        self.global_keyboard_active.store(false, Ordering::Relaxed);
        self.state.clear_source(Source::Gamepad);
        self.state.clear_source(Source::Keyboard);
    }
}

impl App for Ir3dsApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll_scan();
        self.fit_window(ctx);
        let screen = ctx.screen_rect();
        // El modo normal necesita unos 805 px de alto. Si la ventana no llega
        // (el máximo autoajustado es 760), usamos el modo compacto; así no
        // aparece scroll nada más abrir en un portátil de 13".
        self.compact = screen.height() < 820.0 || screen.width() < 1050.0;
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.compact {
                // Misma distribución, pero con tipografía y controles algo más
                // pequeños para que quepan en una pantalla de 13".
                let style = ui.style_mut();
                style.spacing.item_spacing = Vec2::new(5.0, 2.0);
                style.spacing.button_padding = Vec2::new(5.0, 2.0);
                style.spacing.interact_size = Vec2::new(40.0, 18.0);
                style
                    .text_styles
                    .insert(egui::TextStyle::Heading, FontId::proportional(18.0));
                style
                    .text_styles
                    .insert(egui::TextStyle::Body, FontId::proportional(12.5));
                style
                    .text_styles
                    .insert(egui::TextStyle::Button, FontId::proportional(12.5));
                style
                    .text_styles
                    .insert(egui::TextStyle::Small, FontId::proportional(10.5));
                style
                    .text_styles
                    .insert(egui::TextStyle::Monospace, FontId::monospace(12.0));
            }

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.heading(self.strings.title);
                        ui.label(self.strings.by);
                    });
                    ui.label(self.strings.intro);
                    ui.separator();

                    self.connection_ui(ui);
                    ui.separator();

                    let available = ui.available_width();
                    if available >= 700.0 {
                        ui.columns(2, |columns| {
                            self.analog_panel(&mut columns[0], "Circle pad", false);
                            self.analog_panel(&mut columns[0], "C-stick", true);
                            self.touch_panel(&mut columns[0]);
                            self.buttons_panel(&mut columns[1]);
                            self.status_panel(&mut columns[1]);
                        });
                    } else {
                        self.analog_panel(ui, "Circle pad", false);
                        self.analog_panel(ui, "C-stick", true);
                        self.touch_panel(ui);
                        self.buttons_panel(ui);
                        self.status_panel(ui);
                    }

                    ui.separator();
                    self.help_ui(ui);
                });
        });

        // El teclado se actualiza después del dibujado para saber si algún campo
        // de texto tiene el foco y no disparar botones mientras se escribe.
        // Con teclado global activo, el hilo de rdev es el dueño de Source::Keyboard:
        // egui_input no debe limpiarlo cada frame.
        // Ojo: un campo de texto puede seguir "enfocado" cuando la ventana ya
        // perdió el foco. Solo bloqueamos el teclado global si ambas cosas pasan.
        let window_focused = ctx.input(|input| input.focused);
        let typing_here = self.text_focused && window_focused;
        if self.global_keyboard {
            self.global_keyboard_active
                .store(!typing_here, Ordering::Relaxed);
        } else {
            self.global_keyboard_active.store(false, Ordering::Relaxed);
            egui_input::update(&self.state, ctx, !self.text_focused, self.text_focused);
        }
        self.text_focused = false;

        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

impl Ir3dsApp {
    fn connection_ui(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(self.strings.ip_label);
            let response = ui.add(
                TextEdit::singleline(&mut self.ip)
                    .desired_width(140.0)
                    .hint_text(DEFAULT_IP),
            );
            self.text_focused |= response.has_focus();

            ui.label(self.strings.port_label);
            let response = ui.add(egui::DragValue::new(&mut self.port).range(1..=u16::MAX));
            self.text_focused |= response.has_focus();

            ui.label(self.strings.hz_label);
            let response = ui.add(
                egui::DragValue::new(&mut self.rate)
                    .speed(10.0)
                    .range(30..=1000),
            );
            self.text_focused |= response.has_focus();
            if response.changed() && self.connected {
                self.connect();
            }

            let response = ui.checkbox(&mut self.invert_y, self.strings.invert_y);
            if response.changed() && self.connected {
                self.connect();
            }

            if self.connected {
                if ui.button(self.strings.disconnect).clicked() {
                    self.disconnect();
                }
            } else if ui.button(self.strings.connect).clicked() {
                self.connect();
            }
        });

        ui.horizontal_wrapped(|ui| {
            let search = if self.scanning {
                self.strings.scanning
            } else {
                self.strings.search
            };
            if ui.button(search).clicked() && !self.scanning {
                self.start_scan();
            }
            ui.colored_label(Color32::from_rgb(210, 150, 40), self.strings.ir_reminder);
        });
        if let Some(notice) = &self.notice {
            ui.label(notice);
        }
        if !self.discovered.is_empty() {
            ui.horizontal(|ui| {
                ui.label(self.strings.found_ips);
                egui::ComboBox::from_id_salt("discovered-ips")
                    .selected_text(self.ip.as_str())
                    .show_ui(ui, |ui| {
                        for ip in &self.discovered {
                            let text = ip.to_string();
                            ui.selectable_value(&mut self.ip, text.clone(), text);
                        }
                    });
            });
        }

        ui.horizontal(|ui| {
            let mut global = self.global_keyboard;
            let response = ui.checkbox(&mut global, self.strings.global_keyboard);
            if response.changed() {
                self.set_global_keyboard(global);
            }
        });
        ui.label(self.strings.global_keyboard_note);

        ui.horizontal_wrapped(|ui| {
            let mut chosen_lang = self.language;
            egui::ComboBox::from_label(self.strings.language)
                .selected_text(chosen_lang.label())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut chosen_lang, Language::Es, Language::Es.label());
                    ui.selectable_value(&mut chosen_lang, Language::En, Language::En.label());
                });
            if chosen_lang != self.language {
                self.set_language(chosen_lang);
            }

            let lang = self.language;
            let mut chosen_layout = self.layout;
            egui::ComboBox::from_label(self.strings.controller)
                .selected_text(chosen_layout.label(lang))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut chosen_layout,
                        Layout::Microsoft,
                        Layout::Microsoft.label(lang),
                    );
                    ui.selectable_value(
                        &mut chosen_layout,
                        Layout::Nintendo,
                        Layout::Nintendo.label(lang),
                    );
                    ui.selectable_value(
                        &mut chosen_layout,
                        Layout::Classic,
                        Layout::Classic.label(lang),
                    );
                });
            if chosen_layout != self.layout {
                self.set_layout(chosen_layout);
            }
        });
        ui.label(self.strings.layout_help);

        ui.horizontal_wrapped(|ui| {
            let (color, text) = if self.connected {
                (Color32::from_rgb(45, 190, 90), self.strings.connected)
            } else {
                (Color32::from_rgb(210, 150, 40), self.strings.disconnected)
            };
            ui.colored_label(color, text);
            ui.label(format!("{}{}", self.strings.packets, self.stats.packets()));
            ui.label(format!("{}{}", self.strings.errors, self.stats.errors()));
            if self.global_keyboard {
                let active = self.global_keyboard_active.load(Ordering::Relaxed);
                ui.label(if active {
                    self.strings.global_keyboard_on
                } else {
                    self.strings.global_keyboard_off
                });
            }
            if let Some(error) = &self.error {
                ui.colored_label(Color32::RED, error);
            }
            let keyboard_error = self
                .keyboard_error
                .lock()
                .ok()
                .and_then(|slot| slot.clone());
            if let Some(error) = keyboard_error {
                ui.colored_label(
                    Color32::RED,
                    self.strings.global_keyboard_error.replace("{err}", &error),
                );
            }
        });
    }

    fn analog_panel(&mut self, ui: &mut Ui, title: &str, right_stick: bool) {
        let margin = if self.compact { 2.0 } else { 6.0 };
        egui::Frame::group(ui.style())
            .inner_margin(margin)
            .show(ui, |ui| {
                ui.strong(title);
                let size = if self.compact { 96.0 } else { 150.0 };
                let knob_radius = if self.compact { 8.0 } else { 12.0 };
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::splat(size), Sense::click_and_drag());
                let center = rect.center();
                let radius = size * 0.42;
                let value = if right_stick {
                    &mut self.cstick
                } else {
                    &mut self.circle
                };
                let (axis_x, axis_y) = if right_stick {
                    (Axis::CstickX, Axis::CstickY)
                } else {
                    (Axis::CpadX, Axis::CpadY)
                };

                if response.dragged() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let delta = (pos - center) / radius;
                        let len = delta.length();
                        *value = if len > 1.0 {
                            (delta.x / len, delta.y / len)
                        } else {
                            (delta.x, delta.y)
                        };
                    }
                }
                // Como un stick real, vuelve al centro al soltar el ratón.
                if response.drag_stopped() || response.double_clicked() {
                    *value = (0.0, 0.0);
                }

                self.state
                    .set_axis(Source::Gui, axis_x, (value.0 * AXIS_SCALE).round() as i16);
                self.state
                    .set_axis(Source::Gui, axis_y, (value.1 * AXIS_SCALE).round() as i16);

                // Mostramos lo que se está enviando de verdad: el mando tiene
                // prioridad sobre el ratón, así el círculo se mueve también con él.
                let shown = (
                    self.state.effective_axis(axis_x, self.invert_y) as f32 / AXIS_SCALE,
                    self.state.effective_axis(axis_y, self.invert_y) as f32 / AXIS_SCALE,
                );

                let painter = ui.painter();
                painter.circle_filled(center, radius, Color32::from_black_alpha(150));
                painter.circle_stroke(
                    center,
                    radius,
                    Stroke::new(2.0_f32, Color32::from_gray(110)),
                );
                painter.line_segment(
                    [
                        center - Vec2::new(radius, 0.0),
                        center + Vec2::new(radius, 0.0),
                    ],
                    Stroke::new(1.0_f32, Color32::from_gray(70)),
                );
                painter.line_segment(
                    [
                        center - Vec2::new(0.0, radius),
                        center + Vec2::new(0.0, radius),
                    ],
                    Stroke::new(1.0_f32, Color32::from_gray(70)),
                );

                let knob = center + Vec2::new(shown.0 * radius, -shown.1 * radius);
                painter.circle_filled(knob, knob_radius, Color32::from_rgb(80, 170, 255));
                painter.circle_stroke(knob, knob_radius, Stroke::new(2.0_f32, Color32::WHITE));
                ui.label(format!(
                    "X {:+.2} · Y {:+.2}{}",
                    shown.0, shown.1, self.strings.double_click_hint
                ));
            });
    }

    fn touch_panel(&mut self, ui: &mut Ui) {
        let margin = if self.compact { 2.0 } else { 6.0 };
        egui::Frame::group(ui.style())
            .inner_margin(margin)
            .show(ui, |ui| {
                ui.strong(self.strings.touch_title);
                let scale = if self.compact { 0.32 } else { 0.48 };
                let dot_radius = if self.compact { 5.0 } else { 7.0 };
                let size = Vec2::new(TOUCH_WIDTH as f32 * scale, TOUCH_HEIGHT as f32 * scale);
                let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
                let painter = ui.painter();
                painter.rect_filled(rect, 4.0, Color32::from_rgb(28, 32, 40));
                painter.rect_stroke(rect, 4.0, Stroke::new(2.0_f32, Color32::from_gray(100)));

                let to_pos = |point: Pos2| -> (u16, u16) {
                    (
                        ((point.x - rect.min.x) / scale).clamp(0.0, TOUCH_WIDTH as f32 - 1.0)
                            as u16,
                        ((point.y - rect.min.y) / scale).clamp(0.0, TOUCH_HEIGHT as f32 - 1.0)
                            as u16,
                    )
                };
                if let Some(point) = response.interact_pointer_pos() {
                    self.touch_pos = to_pos(point);
                }
                // El ratón activa el toque solo mientras se mantiene pulsado. Si no
                // se está arrastrando, no pisamos el estado: así el botón L3 del
                // mando puede dejarlo activado o desactivado.
                let dragging = response.is_pointer_button_down_on();
                if dragging != self.dragging_touch {
                    self.state.set_touch(dragging);
                    self.dragging_touch = dragging;
                }
                self.state.set_touch_pos(self.touch_pos);
                let touching = self.state.touch_active();

                let dot = Pos2::new(
                    rect.min.x + self.touch_pos.0 as f32 * scale,
                    rect.min.y + self.touch_pos.1 as f32 * scale,
                );
                let color = if touching {
                    Color32::from_rgb(255, 90, 90)
                } else {
                    Color32::from_rgb(90, 120, 150)
                };
                painter.circle_filled(dot, dot_radius, color);
                painter.circle_stroke(dot, dot_radius, Stroke::new(2.0_f32, Color32::WHITE));
                ui.label(format!(
                    "({:3},{:3}) · {}",
                    self.touch_pos.0,
                    self.touch_pos.1,
                    if touching {
                        self.strings.contact_active
                    } else {
                        self.strings.no_contact
                    }
                ));
                ui.label(self.strings.l3_touch);
            });
    }

    fn hold_button(&self, ui: &mut Ui, label: &str, gamepad: Option<&str>, button: VirtualButton) {
        let size = if self.compact {
            Vec2::new(58.0, 38.0)
        } else {
            Vec2::new(74.0, 52.0)
        };
        let label_font = if self.compact { 12.5 } else { 16.0 };
        let gamepad_font = if self.compact { 8.5 } else { 10.0 };
        let label_offset = if self.compact { 7.0 } else { 9.0 };
        let gamepad_offset = if self.compact { 10.0 } else { 13.0 };
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let down = response.is_pointer_button_down_on();
        let enabled = self.state.button_mask() & button.bit() != 0;
        let color = if down || enabled {
            Color32::from_rgb(70, 160, 255)
        } else {
            Color32::from_gray(55)
        };
        ui.painter().rect_filled(rect, 6.0, color);
        ui.painter()
            .rect_stroke(rect, 6.0, Stroke::new(1.5_f32, Color32::from_gray(150)));
        ui.painter().text(
            rect.center() - Vec2::new(0.0, label_offset),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(label_font),
            Color32::WHITE,
        );
        if let Some(gamepad) = gamepad {
            ui.painter().text(
                rect.center() + Vec2::new(0.0, gamepad_offset),
                Align2::CENTER_CENTER,
                gamepad,
                FontId::proportional(gamepad_font),
                Color32::from_gray(220),
            );
        }
        self.state.set_button(Source::Gui, button, down);
    }

    /// Cruceta dibujada en forma de "+". Mantén pulsada una punta con el ratón;
    /// las esquinas pulsan dos direcciones a la vez (diagonales).
    fn dpad(&mut self, ui: &mut Ui) {
        let size = if self.compact { 92.0 } else { 138.0 };
        let arrow_font = if self.compact { 16.0 } else { 22.0 };
        let cell = size / 3.0;
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click_and_drag());
        let center = rect.center();
        let mut pressed = [false; 4]; // arriba, abajo, izquierda, derecha

        if response.is_pointer_button_down_on() {
            if let Some(point) = response.interact_pointer_pos() {
                let col = ((point.x - rect.min.x) / cell).clamp(0.0, 2.0) as usize;
                let row = ((point.y - rect.min.y) / cell).clamp(0.0, 2.0) as usize;
                match (col, row) {
                    (1, 0) => pressed[0] = true,
                    (1, 2) => pressed[1] = true,
                    (0, 1) => pressed[2] = true,
                    (2, 1) => pressed[3] = true,
                    (0, 0) => {
                        pressed[0] = true;
                        pressed[2] = true;
                    }
                    (2, 0) => {
                        pressed[0] = true;
                        pressed[3] = true;
                    }
                    (0, 2) => {
                        pressed[1] = true;
                        pressed[2] = true;
                    }
                    (2, 2) => {
                        pressed[1] = true;
                        pressed[3] = true;
                    }
                    _ => {}
                }
            }
        }

        let dpad_bits = VirtualButton::Up.bit()
            | VirtualButton::Down.bit()
            | VirtualButton::Left.bit()
            | VirtualButton::Right.bit();
        let mut dpad_pressed = 0u32;
        if pressed[0] {
            dpad_pressed |= VirtualButton::Up.bit();
        }
        if pressed[1] {
            dpad_pressed |= VirtualButton::Down.bit();
        }
        if pressed[2] {
            dpad_pressed |= VirtualButton::Left.bit();
        }
        if pressed[3] {
            dpad_pressed |= VirtualButton::Right.bit();
        }
        self.state
            .set_masked_buttons(Source::Gui, dpad_bits, dpad_pressed);

        let painter = ui.painter();
        painter.rect_filled(
            Rect::from_center_size(center, Vec2::new(cell, size)),
            8.0,
            Color32::from_gray(38),
        );
        painter.rect_filled(
            Rect::from_center_size(center, Vec2::new(size, cell)),
            8.0,
            Color32::from_gray(38),
        );

        let arms = [
            (
                center + Vec2::new(0.0, -cell),
                pressed[0],
                VirtualButton::Up,
                "^",
            ),
            (
                center + Vec2::new(0.0, cell),
                pressed[1],
                VirtualButton::Down,
                "v",
            ),
            (
                center + Vec2::new(-cell, 0.0),
                pressed[2],
                VirtualButton::Left,
                "<",
            ),
            (
                center + Vec2::new(cell, 0.0),
                pressed[3],
                VirtualButton::Right,
                ">",
            ),
        ];
        for (arm_center, active, button, arrow) in arms {
            let color = if active || self.state.button_mask() & button.bit() != 0 {
                Color32::from_rgb(70, 160, 255)
            } else {
                Color32::from_gray(60)
            };
            let arm = Rect::from_center_size(arm_center, Vec2::splat(cell - 6.0));
            painter.rect_filled(arm, 8.0, color);
            painter.rect_stroke(arm, 8.0, Stroke::new(1.5_f32, Color32::from_gray(150)));
            painter.text(
                arm_center,
                Align2::CENTER_CENTER,
                arrow,
                FontId::proportional(arrow_font),
                Color32::WHITE,
            );
        }
    }

    fn buttons_panel(&mut self, ui: &mut Ui) {
        let layout = self.layout;
        let lang = self.language;
        let gp = |button| gamepad::gamepad_name(button, layout, lang);
        let margin = if self.compact { 2.0 } else { 6.0 };
        egui::Frame::group(ui.style())
            .inner_margin(margin)
            .show(ui, |ui| {
                ui.strong(self.strings.buttons_title);
                ui.horizontal_wrapped(|ui| {
                    self.hold_button(ui, "A", gp(VirtualButton::A), VirtualButton::A);
                    self.hold_button(ui, "B", gp(VirtualButton::B), VirtualButton::B);
                    self.hold_button(ui, "X", gp(VirtualButton::X), VirtualButton::X);
                    self.hold_button(ui, "Y", gp(VirtualButton::Y), VirtualButton::Y);
                    self.hold_button(ui, "L", gp(VirtualButton::L), VirtualButton::L);
                    self.hold_button(ui, "R", gp(VirtualButton::R), VirtualButton::R);
                });
                ui.horizontal_wrapped(|ui| {
                    self.hold_button(ui, "ZL", gp(VirtualButton::ZL), VirtualButton::ZL);
                    self.hold_button(ui, "ZR", gp(VirtualButton::ZR), VirtualButton::ZR);
                    self.hold_button(ui, "START", gp(VirtualButton::Start), VirtualButton::Start);
                    self.hold_button(
                        ui,
                        "SELECT",
                        gp(VirtualButton::Select),
                        VirtualButton::Select,
                    );
                    self.hold_button(ui, "HOME", gp(VirtualButton::Home), VirtualButton::Home);
                    self.hold_button(ui, "POWER", gp(VirtualButton::Power), VirtualButton::Power);
                });
                ui.label(self.strings.home_note);
                ui.horizontal(|ui| {
                    self.dpad(ui);
                    ui.vertical(|ui| {
                        ui.label(self.strings.dpad_hint1);
                        ui.label(self.strings.dpad_hint2);
                        ui.label(self.strings.dpad_pad);
                        ui.add_space(if self.compact { 4.0 } else { 8.0 });
                        self.hold_button(
                            ui,
                            self.strings.long_power,
                            gp(VirtualButton::PowerLong),
                            VirtualButton::PowerLong,
                        );
                        ui.label(self.strings.long_power_note);
                    });
                });
            });
    }

    fn status_panel(&mut self, ui: &mut Ui) {
        let margin = if self.compact { 2.0 } else { 6.0 };
        egui::Frame::group(ui.style())
            .inner_margin(margin)
            .show(ui, |ui| {
                ui.strong(self.strings.status_title);
                let packet = self.current_frame().encode();
                let hex: String = packet
                    .iter()
                    .map(|byte| format!("{byte:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                ui.monospace(hex);
                let frame = self.current_frame();
                ui.label(format!(
                    "HID {:03X} · cpad {:04X} · cstick {:04X}",
                    frame.hid, frame.cpad.0, frame.cstick.0
                ));
                ui.label(format!(
                    "touch {:?} · ZL {} · ZR {} · HOME {} · POWER {}",
                    frame.touch, frame.zl, frame.zr, frame.home, frame.power
                ));
                ui.label(format!("{}{} bytes", self.strings.size, PACKET_SIZE));
            });
    }

    fn help_ui(&self, ui: &mut Ui) {
        ui.collapsing(self.strings.help_title, |ui| {
            ui.strong(self.strings.keyboard_title);
            ui.label(self.strings.keyboard_map);
            ui.separator();
            ui.label(gamepad::mapping_text(self.layout, self.language));
        });
    }
}
