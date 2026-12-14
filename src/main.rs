#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calculator;
mod character;

use calculator::{Calculator, KeyAction, Mood};
use character::CharacterRenderer;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Key, Layout, Pos2, Rect, Sense, Stroke, Vec2,
};
use std::time::Duration;

struct MoodCalc {
    calculator: Calculator,
    renderer: CharacterRenderer,
}

impl Default for MoodCalc {
    fn default() -> Self {
        Self {
            calculator: Calculator::default(),
            renderer: CharacterRenderer::default(),
        }
    }
}

impl eframe::App for MoodCalc {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());

        let now = ctx.input(|input| input.time);

        if self
            .calculator
            .dance_until
            .map_or(false, |end| now >= end)
        {
            self.calculator.dance_until = None;
        }

        let dancing = self.calculator.dance_until.is_some();

        self.renderer.update(now, dancing);
        handle_keyboard(ctx, &mut self.calculator, now);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(9, 12, 25))
                    .inner_margin(egui::Margin::same(14.0_f32)),
            )
            .show(ctx, |ui| {
                let available = ui.available_size();

                ui.vertical_centered(|ui| {
                    draw_header(ui, self.calculator.mood, dancing);
                    ui.add_space(8.0_f32);

                    if available.x < 690.0_f32 {
                        draw_mobile_layout(
                            ui,
                            &mut self.calculator,
                            &self.renderer,
                            dancing,
                            now,
                        );
                    } else {
                        draw_desktop_layout(
                            ui,
                            &mut self.calculator,
                            &self.renderer,
                            dancing,
                            now,
                        );
                    }
                });
            });

        ctx.request_repaint_after(if dancing {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(50)
        });
    }
}

fn draw_header(ui: &mut egui::Ui, mood: Mood, dancing: bool) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("✦")
                .size(28.0_f32)
                .color(Color32::from_rgb(255, 209, 102)),
        );

        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("MOOD CALC")
                    .font(FontId::proportional(29.0_f32))
                    .strong()
                    .color(Color32::from_rgb(245, 247, 255)),
            );

            ui.label(
                egui::RichText::new("A calculator with emotional support")
                    .font(FontId::proportional(13.0_f32))
                    .color(Color32::from_rgb(142, 153, 181)),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let status = if dancing {
                "DANCING!"
            } else {
                mood.label()
            };

            draw_glow_pill(ui, status, mood.color());
        });
    });
}

fn draw_glow_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(13.0_f32),
        Color32::WHITE,
    );

    let desired = Vec2::new(galley.size().x + 28.0_f32, 32.0_f32);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());

    ui.painter()
        .rect_filled(rect, 16.0_f32, Color32::from_rgb(22, 28, 48));

    ui.painter().rect_stroke(
        rect,
        16.0_f32,
        Stroke::new(1.0_f32, color.gamma_multiply(0.65_f32)),
    );

    ui.painter().circle_filled(
        rect.left_center() + Vec2::new(13.0_f32, 0.0_f32),
        4.0_f32,
        color,
    );

    ui.painter().galley(
        rect.left_center() + Vec2::new(22.0_f32, 0.0_f32),
        galley,
        Color32::WHITE,
    );
}

fn draw_desktop_layout(
    ui: &mut egui::Ui,
    calculator: &mut Calculator,
    renderer: &CharacterRenderer,
    dancing: bool,
    now: f64,
) {
    ui.horizontal_top(|ui| {
        ui.add_space(4.0_f32);

        ui.vertical(|ui| {
            ui.add_space(2.0_f32);
            draw_character_panel(ui, renderer, calculator, dancing, now);
            ui.add_space(10.0_f32);
            draw_message_panel(ui, calculator);
        });

        ui.add_space(12.0_f32);

        ui.vertical(|ui| {
            ui.add_space(2.0_f32);
            draw_display_panel(ui, calculator);
            ui.add_space(12.0_f32);
            draw_keypad(ui, calculator, now);
        });
    });
}

fn draw_mobile_layout(
    ui: &mut egui::Ui,
    calculator: &mut Calculator,
    renderer: &CharacterRenderer,
    dancing: bool,
    now: f64,
) {
    draw_display_panel(ui, calculator);
    ui.add_space(9.0_f32);

    draw_character_panel(ui, renderer, calculator, dancing, now);
    ui.add_space(9.0_f32);

    draw_message_panel(ui, calculator);
    ui.add_space(9.0_f32);

    draw_keypad(ui, calculator, now);
}

fn draw_character_panel(
    ui: &mut egui::Ui,
    renderer: &CharacterRenderer,
    calculator: &Calculator,
    dancing: bool,
    now: f64,
) {
    let desired = if ui.available_width() > 650.0_f32 {
        Vec2::new(320.0_f32, 420.0_f32)
    } else {
        Vec2::new(245.0_f32, 310.0_f32)
    };

    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());

    draw_neon_frame(ui.painter(), rect, calculator.mood.color());

    let inset = 5.0_f32;

    let stage_rect = Rect::from_min_max(
        rect.left_top() + Vec2::splat(inset),
        rect.right_bottom() - Vec2::splat(inset),
    );

    renderer.draw(
        ui.painter(),
        stage_rect,
        calculator.mood,
        dancing,
        now,
    );
}

fn draw_neon_frame(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
) {
    painter.rect_filled(
        rect,
        22.0_f32,
        Color32::from_rgb(15, 20, 37),
    );

    for (offset, alpha) in [(0.0_f32, 0.16_f32), (3.0_f32, 0.07_f32)] {
        painter.rect_stroke(
            rect.expand(offset),
            22.0_f32,
            Stroke::new(2.0_f32, color.gamma_multiply(alpha)),
        );
    }

    painter.rect_stroke(
        rect,
        22.0_f32,
        Stroke::new(1.5_f32, color.gamma_multiply(0.75_f32)),
    );
}

fn draw_message_panel(ui: &mut egui::Ui, calculator: &Calculator) {
    let height = 52.0_f32;

    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        Sense::hover(),
    );

    ui.painter()
        .rect_filled(rect, 13.0_f32, Color32::from_rgb(20, 26, 46));

    ui.painter().rect_stroke(
        rect,
        13.0_f32,
        Stroke::new(
            1.0_f32,
            calculator.mood.color().gamma_multiply(0.42_f32),
        ),
    );

    ui.painter().text(
        rect.left_center() + Vec2::new(15.0_f32, 0.0_f32),
        Align2::LEFT_CENTER,
        calculator.message.as_str(),
        FontId::proportional(13.0_f32),
        Color32::from_rgb(205, 213, 235),
    );
}

fn draw_display_panel(ui: &mut egui::Ui, calculator: &Calculator) {
    let width = ui.available_width().min(430.0_f32);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(width, 132.0_f32),
        Sense::hover(),
    );

    ui.painter()
        .rect_filled(rect, 20.0_f32, Color32::from_rgb(11, 17, 32));

    ui.painter().rect_stroke(
        rect,
        20.0_f32,
        Stroke::new(1.0_f32, Color32::from_rgb(67, 83, 121)),
    );

    ui.painter().rect_filled(
        Rect::from_min_max(
            rect.left_top() + Vec2::new(7.0_f32, 7.0_f32),
            Pos2::new(
                rect.left() + rect.width() * 0.45_f32,
                rect.top() + 45.0_f32,
            ),
        ),
        14.0_f32,
        Color32::from_white_alpha(8),
    );

    let expression = if calculator.expression.is_empty() {
        "0".to_owned()
    } else {
        calculator.expression.clone()
    };

    let answer = if calculator.result.is_empty() {
        "—".to_owned()
    } else {
        calculator.result.clone()
    };

    ui.painter().text(
        rect.left_top() + Vec2::new(19.0_f32, 18.0_f32),
        Align2::LEFT_TOP,
        expression,
        FontId::proportional(20.0_f32),
        Color32::from_rgb(148, 163, 197),
    );

    ui.painter().text(
        rect.right_bottom() + Vec2::new(-18.0_f32, -15.0_f32),
        Align2::RIGHT_BOTTOM,
        answer,
        FontId::proportional(38.0_f32),
        Color32::from_rgb(255, 214, 104),
    );
}

fn draw_keypad(
    ui: &mut egui::Ui,
    calculator: &mut Calculator,
    now: f64,
) {
    let rows = [
        [
            KeyAction::Clear,
            KeyAction::Backspace,
            KeyAction::OpenParen,
            KeyAction::CloseParen,
        ],
        [
            KeyAction::Digit('7'),
            KeyAction::Digit('8'),
            KeyAction::Digit('9'),
            KeyAction::Divide,
        ],
        [
            KeyAction::Digit('4'),
            KeyAction::Digit('5'),
            KeyAction::Digit('6'),
            KeyAction::Multiply,
        ],
        [
            KeyAction::Digit('1'),
            KeyAction::Digit('2'),
            KeyAction::Digit('3'),
            KeyAction::Subtract,
        ],
        [
            KeyAction::Digit('0'),
            KeyAction::Decimal,
            KeyAction::Power,
            KeyAction::Add,
        ],
    ];

    egui::Grid::new("keypad")
        .spacing(Vec2::new(7.0_f32, 7.0_f32))
        .show(ui, |ui| {
            for row in &rows {
                for action in row.iter().copied() {
                    if draw_3d_button(ui, action) {
                        calculator.press(action, now);
                    }
                }

                ui.end_row();
            }
        });

    ui.add_space(7.0_f32);

    if draw_3d_button_with_size(
        ui,
        KeyAction::Equals,
        Vec2::new(265.0_f32, 48.0_f32),
    ) {
        calculator.press(KeyAction::Equals, now);
    }
}

fn draw_3d_button(ui: &mut egui::Ui, action: KeyAction) -> bool {
    draw_3d_button_with_size(
        ui,
        action,
        Vec2::new(61.0_f32, 48.0_f32),
    )
}

fn draw_3d_button_with_size(
    ui: &mut egui::Ui,
    action: KeyAction,
    size: Vec2,
) -> bool {
    let label = action.label();

    let color = match action {
        KeyAction::Clear => Color32::from_rgb(137, 77, 187),
        KeyAction::Backspace => Color32::from_rgb(92, 91, 174),
        KeyAction::Equals => Color32::from_rgb(238, 135, 56),

        KeyAction::Add
        | KeyAction::Subtract
        | KeyAction::Multiply
        | KeyAction::Divide
        | KeyAction::Power
        | KeyAction::OpenParen
        | KeyAction::CloseParen => Color32::from_rgb(53, 125, 184),

        _ => Color32::from_rgb(53, 64, 94),
    };

    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let pressed = response.is_pointer_button_down_on();
    let hovered = response.hovered();
    let depth = if pressed { 2.0_f32 } else { 5.0_f32 };

    ui.painter().rect_filled(
        Rect::from_min_max(
            rect.left_bottom() - Vec2::new(0.0_f32, depth),
            rect.right_bottom() + Vec2::new(0.0_f32, depth),
        ),
        10.0_f32,
        color.gamma_multiply(0.38_f32),
    );

    let face_color = if pressed {
        color.gamma_multiply(0.78_f32)
    } else if hovered {
        color.gamma_multiply(1.12_f32)
    } else {
        color
    };

    ui.painter()
        .rect_filled(rect, 10.0_f32, face_color);

    ui.painter().rect_stroke(
        rect,
        10.0_f32,
        Stroke::new(
            1.0_f32,
            if hovered {
                Color32::from_white_alpha(80)
            } else {
                Color32::from_white_alpha(32)
            },
        ),
    );

    ui.painter().rect_filled(
        Rect::from_min_max(
            rect.left_top() + Vec2::new(3.0_f32, 3.0_f32),
            Pos2::new(rect.right() - 3.0_f32, rect.top() + 15.0_f32),
        ),
        7.0_f32,
        Color32::from_white_alpha(if pressed { 10 } else { 22 }),
    );

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(19.0_f32),
        Color32::WHITE,
    );

    response.clicked()
}

fn handle_keyboard(
    ctx: &egui::Context,
    calculator: &mut Calculator,
    now: f64,
) {
    let mut action = None;

    ctx.input_mut(|input| {
        for event in &input.events {
            if let egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                ..
            } = event
            {
                action = match key {
                    Key::Num0 => Some(KeyAction::Digit('0')),
                    Key::Num1 => Some(KeyAction::Digit('1')),
                    Key::Num2 => Some(KeyAction::Digit('2')),
                    Key::Num3 => Some(KeyAction::Digit('3')),
                    Key::Num4 => Some(KeyAction::Digit('4')),
                    Key::Num5 => Some(KeyAction::Digit('5')),
                    Key::Num6 => Some(KeyAction::Digit('6')),
                    Key::Num7 => Some(KeyAction::Digit('7')),
                    Key::Num8 => Some(KeyAction::Digit('8')),
                    Key::Num9 => Some(KeyAction::Digit('9')),
                    Key::Plus => Some(KeyAction::Add),
                    Key::Minus => Some(KeyAction::Subtract),
                    Key::Slash => Some(KeyAction::Divide),
                    Key::Period => Some(KeyAction::Decimal),
                    Key::Enter | Key::Equals => Some(KeyAction::Equals),
                    Key::Backspace => Some(KeyAction::Backspace),
                    Key::Delete | Key::Escape => Some(KeyAction::Clear),
                    Key::OpenBracket => Some(KeyAction::OpenParen),
                    Key::CloseBracket => Some(KeyAction::CloseParen),
                    _ => None,
                };
            }
        }
    });

    if let Some(action) = action {
        calculator.press(action, now);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 680.0])
            .with_min_inner_size([360.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Mood Calc — Cinematic Edition",
        options,
        Box::new(|_creation_context| Box::new(MoodCalc::default())),
    )
}
