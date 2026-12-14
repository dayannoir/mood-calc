#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Mood {
    Happy,
    Thinking,
    Tired,
    Angry,
    Sad,
}

impl Mood {
    fn label(self) -> &'static str {
        match self {
            Mood::Happy => "HAPPY",
            Mood::Thinking => "THINKING",
            Mood::Tired => "TIRED",
            Mood::Angry => "ANGRY",
            Mood::Sad => "SAD",
        }
    }

    fn color(self) -> Color32 {
        match self {
            Mood::Happy => Color32::from_rgb(105, 220, 150),
            Mood::Thinking => Color32::from_rgb(115, 190, 245),
            Mood::Tired => Color32::from_rgb(245, 200, 100),
            Mood::Angry => Color32::from_rgb(245, 110, 105),
            Mood::Sad => Color32::from_rgb(150, 160, 245),
        }
    }

    fn after_calculation(expression: &str, result: f64) -> Self {
        let operators = expression
            .chars()
            .filter(|ch| "+-*/^".contains(*ch))
            .count();

        if operators >= 4 {
            Mood::Angry
        } else if operators >= 2 {
            Mood::Tired
        } else if result < 0.0 {
            Mood::Sad
        } else {
            Mood::Happy
        }
    }
}

struct MoodCalc {
    expression: String,
    result: String,
    mood: Mood,
    message: String,
    just_calculated: bool,
    calculations: u32,
    dance_until: Option<f64>,
}

impl Default for MoodCalc {
    fn default() -> Self {
        Self {
            expression: String::new(),
            result: "0".to_owned(),
            mood: Mood::Happy,
            message: "Ready for some questionable math?".to_owned(),
            just_calculated: false,
            calculations: 0,
            dance_until: None,
        }
    }
}

impl MoodCalc {
    fn press(&mut self, key: &str, now: f64) {
        match key {
            "clear" => {
                *self = Self::default();
            }
            "backspace" => {
                if self.just_calculated {
                    if self.result == "Error" {
                        self.expression.clear();
                    } else {
                        self.expression = self.result.clone();
                    }
                    self.just_calculated = false;
                }

                self.expression.pop();
                self.result.clear();
                self.mood = Mood::Thinking;
                self.message = "Editing... this is serious.".to_owned();
                self.dance_until = None;
            }
            "=" => self.calculate(now),
            _ => {
                if self.just_calculated {
                    let is_operator = matches!(key, "+" | "-" | "*" | "/");

                    if self.result != "Error" && is_operator {
                        self.expression = self.result.clone();
                    } else {
                        self.expression.clear();
                    }

                    self.just_calculated = false;
                }

                self.expression.push_str(key);
                self.result.clear();
                self.mood = Mood::Thinking;
                self.message = "Wait... I'm pretending to be a genius.".to_owned();
                self.dance_until = None;
            }
        }
    }

    fn calculate(&mut self, now: f64) {
        if self.expression.trim().is_empty() {
            return;
        }

        let input = self.expression.clone();

        match meval::eval_str(&input) {
            Ok(value) if value.is_finite() => {
                self.calculations += 1;
                self.result = format_number(value);
                self.mood = Mood::after_calculation(&input, value);

                let mood_message = match self.mood {
                    Mood::Happy => "That was easy. I barely woke up.",
                    Mood::Thinking => "Let me think about that.",
                    Mood::Tired => "My brain needs a coffee.",
                    Mood::Angry => "I want to speak to the math manager.",
                    Mood::Sad => "A negative answer. Mood checks out.",
                };
                self.message = mood_message.to_owned();
                self.just_calculated = true;

                let should_dance =
                    self.calculations % 6 == 0 || rand::random::<u8>() % 6 == 0;

                if should_dance {
                    self.dance_until = Some(now + 2.8);
                    self.message = "Correct answer. Tiny dance break!".to_owned();
                } else {
                    self.dance_until = None;
                }
            }
            _ => {
                self.result = "Error".to_owned();
                self.mood = Mood::Angry;
                self.message = "Math error. I'm blaming the buttons.".to_owned();
                self.just_calculated = true;
                self.dance_until = None;
            }
        }
    }
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }

    if value.abs() >= 1_000_000_000_000.0 || value.abs() < 0.000_000_1 {
        return format!("{:.5e}", value);
    }

    if value.fract() == 0.0 {
        return format!("{:.0}", value);
    }

    let mut text = format!("{:.8}", value);

    while text.ends_with('0') {
        text.pop();
    }

    if text.ends_with('.') {
        text.pop();
    }

    text
}

impl eframe::App for MoodCalc {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());

        let now = ctx.input(|input| input.time);

        if self.dance_until.map_or(false, |end| now >= end) {
            self.dance_until = None;
        }

        let dancing = self.dance_until.is_some();

        let keys: [[(&str, &str); 4]; 5] = [
            [("C", "clear"), ("DEL", "backspace"), ("(", "("), (")", ")")],
            [("7", "7"), ("8", "8"), ("9", "9"), ("÷", "/")],
            [("4", "4"), ("5", "5"), ("6", "6"), ("×", "*")],
            [("1", "1"), ("2", "2"), ("3", "3"), ("−", "-")],
            [("0", "0"), (".", "."), ("=", "="), ("+", "+")],
        ];

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(25, 29, 45))
                    .inner_margin(16.0),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("MOOD CALC")
                            .size(30.0)
                            .strong()
                            .color(Color32::from_rgb(245, 190, 115)),
                    );
                    ui.label("A calculator with an emotional support human.");
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(12.0);

                ui.columns(2, |columns| {
                    columns[0].vertical_centered(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(280.0, 285.0), Sense::hover());

                        draw_character(ui.painter(), rect, self.mood, dancing, now);

                        let status = if dancing {
                            "DANCE BREAK!"
                        } else {
                            self.mood.label()
                        };

                        let status_color = if dancing {
                            Color32::from_rgb(255, 190, 90)
                        } else {
                            self.mood.color()
                        };

                        ui.label(
                            egui::RichText::new(status)
                                .size(22.0)
                                .strong()
                                .color(status_color),
                        );
                        ui.label(self.message.as_str());
                    });

                    columns[1].vertical_centered(|ui| {
                        ui.add_space(12.0);
                        ui.label("EXPRESSION");

                        let expression = if self.expression.is_empty() {
                            "0".to_owned()
                        } else {
                            self.expression.clone()
                        };

                        ui.label(
                            egui::RichText::new(expression)
                                .size(22.0)
                                .color(Color32::from_rgb(220, 225, 240)),
                        );

                        let answer = if self.result.is_empty() {
                            "—".to_owned()
                        } else {
                            self.result.clone()
                        };

                        ui.label(
                            egui::RichText::new(format!("= {answer}"))
                                .size(30.0)
                                .strong()
                                .color(Color32::from_rgb(245, 190, 115)),
                        );

                        ui.add_space(12.0);

                        egui::Grid::new("calculator_keys")
                            .spacing(Vec2::new(7.0, 7.0))
                            .show(ui, |ui| {
                                for row in keys.iter() {
                                    for &(label, action) in row.iter() {
                                        let fill = match action {
                                            "clear" | "backspace" => {
                                                Color32::from_rgb(100, 70, 120)
                                            }
                                            "=" => Color32::from_rgb(210, 115, 65),
                                            "+" | "-" | "*" | "/" | "(" | ")" => {
                                                Color32::from_rgb(60, 85, 120)
                                            }
                                            _ => Color32::from_rgb(45, 55, 78),
                                        };

                                        let button = egui::Button::new(
                                            egui::RichText::new(label).size(19.0).strong(),
                                        )
                                        .fill(fill);

                                        if ui
                                            .add_sized(Vec2::new(65.0, 48.0), button)
                                            .clicked()
                                        {
                                            self.press(action, now);
                                        }
                                    }

                                    ui.end_row();
                                }
                            });

                        ui.add_space(10.0);
                        ui.label("Sometimes the answer comes with a dance.");
                    });
                });
            });

        let repaint_delay = if dancing {
            Duration::from_millis(33)
        } else {
            Duration::from_millis(120)
        };

        ctx.request_repaint_after(repaint_delay);
    }
}

fn draw_character(
    painter: &egui::Painter,
    rect: Rect,
    mood: Mood,
    dancing: bool,
    time: f64,
) {
    painter.rect_filled(rect, 20.0, Color32::from_rgb(38, 44, 65));
    painter.rect_stroke(
        rect,
        20.0,
        Stroke::new(1.0, Color32::from_rgb(65, 75, 100)),
    );

    let center = rect.center();
    let cx = center.x;

    let wave = if dancing {
        (time * 9.0).sin() as f32
    } else {
        0.0
    };
    let hop = if dancing {
        wave.abs() * 8.0
    } else {
        ((time * 1.7).sin() * 1.5) as f32
    };

    let skin = Color32::from_rgb(245, 190, 150);
    let hair = Color32::from_rgb(60, 40, 45);
    let ink = Color32::from_rgb(45, 35, 45);
    let shirt = Color32::from_rgb(100, 165, 225);
    let pants = Color32::from_rgb(55, 65, 100);
    let shoes = Color32::from_rgb(45, 40, 50);

    let body_y = center.y + 32.0 - hop;
    let head = Pos2::new(cx, center.y - 49.0 - hop);

    // Shadow
    painter.rect_filled(
        Rect::from_center_size(
            Pos2::new(cx, center.y + 127.0),
            Vec2::new(100.0, 12.0),
        ),
        6.0,
        Color32::from_rgb(28, 32, 48),
    );

    // Legs
    let kick = if dancing { wave * 8.0 } else { 0.0 };
    let lift = if dancing { wave * 5.0 } else { 0.0 };

    let left_foot = Pos2::new(cx - 28.0 + kick, center.y + 118.0 - hop + lift);
    let right_foot = Pos2::new(cx + 28.0 - kick, center.y + 118.0 - hop - lift);

    painter.line_segment(
        [Pos2::new(cx - 17.0, body_y + 30.0), left_foot],
        Stroke::new(8.0, pants),
    );
    painter.line_segment(
        [Pos2::new(cx + 17.0, body_y + 30.0), right_foot],
        Stroke::new(8.0, pants),
    );
    painter.line_segment(
        [left_foot, Pos2::new(left_foot.x - 9.0, left_foot.y)],
        Stroke::new(8.0, shoes),
    );
    painter.line_segment(
        [right_foot, Pos2::new(right_foot.x + 9.0, right_foot.y)],
        Stroke::new(8.0, shoes),
    );

    // Arms
    let left_hand = if dancing {
        Pos2::new(cx - 76.0, body_y - 43.0 + wave * 10.0)
    } else {
        Pos2::new(cx - 73.0, body_y + 28.0)
    };

    let right_hand = if dancing {
        Pos2::new(cx + 76.0, body_y - 43.0 - wave * 10.0)
    } else {
        Pos2::new(cx + 73.0, body_y + 28.0)
    };

    painter.line_segment(
        [Pos2::new(cx - 30.0, body_y - 17.0), left_hand],
        Stroke::new(8.0, skin),
    );
    painter.line_segment(
        [Pos2::new(cx + 30.0, body_y - 17.0), right_hand],
        Stroke::new(8.0, skin),
    );
    painter.circle_filled(left_hand, 6.0, skin);
    painter.circle_filled(right_hand, 6.0, skin);

    // Neck and body
    painter.rect_filled(
        Rect::from_center_size(
            Pos2::new(cx, body_y - 37.0),
            Vec2::new(20.0, 24.0),
        ),
        6.0,
        skin,
    );

    let body = Rect::from_center_size(
        Pos2::new(cx, body_y),
        Vec2::new(72.0, 78.0),
    );
    painter.rect_filled(body, 17.0, shirt);
    painter.rect_stroke(body, 17.0, Stroke::new(2.0, Color32::from_rgb(70, 120, 180)));
    painter.circle_filled(
        Pos2::new(cx, body_y + 2.0),
        5.0,
        Color32::from_rgb(255, 225, 130),
    );

    // Head and hair
    painter.circle_filled(head, 42.0, skin);
    painter.circle_stroke(head, 42.0, Stroke::new(2.0, ink));

    painter.rect_filled(
        Rect::from_center_size(
            Pos2::new(cx, head.y - 28.0),
            Vec2::new(54.0, 24.0),
        ),
        10.0,
        hair,
    );
    painter.circle_filled(Pos2::new(cx - 22.0, head.y - 27.0), 12.0, hair);
    painter.circle_filled(Pos2::new(cx + 22.0, head.y - 27.0), 12.0, hair);

    // Eyes
    let eye_y = head.y - 3.0;
    let eye_radius = if mood == Mood::Tired { 6.0 } else { 7.5 };
    let pupil_shift = if mood == Mood::Thinking { 3.0 } else { 0.0 };
    let blinking = time.rem_euclid(4.2) < 0.12;

    for eye_x in [cx - 15.0, cx + 15.0] {
        if blinking {
            painter.line_segment(
                [
                    Pos2::new(eye_x - 5.0, eye_y),
                    Pos2::new(eye_x + 5.0, eye_y),
                ],
                Stroke::new(2.5, ink),
            );
        } else {
            painter.circle_filled(
                Pos2::new(eye_x, eye_y),
                eye_radius,
                Color32::WHITE,
            );
            painter.circle_filled(
                Pos2::new(eye_x + pupil_shift, eye_y + 1.0),
                3.2,
                ink,
            );
        }
    }

    // Eyebrows
    match mood {
        Mood::Happy => {}
        Mood::Thinking => {
            painter.line_segment(
                [
                    Pos2::new(cx - 24.0, eye_y - 12.0),
                    Pos2::new(cx - 8.0, eye_y - 14.0),
                ],
                Stroke::new(3.0, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(cx + 8.0, eye_y - 10.0),
                    Pos2::new(cx + 24.0, eye_y - 10.0),
                ],
                Stroke::new(3.0, ink),
            );
        }
        Mood::Tired => {
            painter.line_segment(
                [
                    Pos2::new(cx - 24.0, eye_y - 11.0),
                    Pos2::new(cx - 8.0, eye_y - 10.0),
                ],
                Stroke::new(3.0, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(cx + 8.0, eye_y - 10.0),
                    Pos2::new(cx + 24.0, eye_y - 11.0),
                ],
                Stroke::new(3.0, ink),
            );
        }
        Mood::Angry => {
            painter.line_segment(
                [
                    Pos2::new(cx - 25.0, eye_y - 14.0),
                    Pos2::new(cx - 8.0, eye_y - 7.0),
                ],
                Stroke::new(3.5, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(cx + 8.0, eye_y - 7.0),
                    Pos2::new(cx + 25.0, eye_y - 14.0),
                ],
                Stroke::new(3.5, ink),
            );
        }
        Mood::Sad => {
            painter.line_segment(
                [
                    Pos2::new(cx - 25.0, eye_y - 11.0),
                    Pos2::new(cx - 8.0, eye_y - 16.0),
                ],
                Stroke::new(3.0, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(cx + 8.0, eye_y - 16.0),
                    Pos2::new(cx + 25.0, eye_y - 11.0),
                ],
                Stroke::new(3.0, ink),
            );
        }
    }

    // Mouth
    let mouth_y = head.y + 19.0;

    match mood {
        Mood::Happy => draw_polyline(
            painter,
            &[
                Pos2::new(cx - 13.0, mouth_y),
                Pos2::new(cx - 7.0, mouth_y + 7.0),
                Pos2::new(cx, mouth_y + 9.0),
                Pos2::new(cx + 7.0, mouth_y + 7.0),
                Pos2::new(cx + 13.0, mouth_y),
            ],
            Stroke::new(3.0, ink),
        ),
        Mood::Thinking => draw_polyline(
            painter,
            &[
                Pos2::new(cx - 12.0, mouth_y + 2.0),
                Pos2::new(cx - 4.0, mouth_y),
                Pos2::new(cx + 4.0, mouth_y + 4.0),
                Pos2::new(cx + 12.0, mouth_y + 1.0),
            ],
            Stroke::new(3.0, ink),
        ),
        Mood::Tired => {
            painter.line_segment(
                [
                    Pos2::new(cx - 10.0, mouth_y + 3.0),
                    Pos2::new(cx + 10.0, mouth_y + 3.0),
                ],
                Stroke::new(3.0, ink),
            );
        }
        Mood::Angry => draw_polyline(
            painter,
            &[
                Pos2::new(cx - 12.0, mouth_y),
                Pos2::new(cx - 5.0, mouth_y + 4.0),
                Pos2::new(cx + 3.0, mouth_y),
                Pos2::new(cx + 11.0, mouth_y + 4.0),
            ],
            Stroke::new(3.0, ink),
        ),
        Mood::Sad => draw_polyline(
            painter,
            &[
                Pos2::new(cx - 12.0, mouth_y + 6.0),
                Pos2::new(cx - 6.0, mouth_y),
                Pos2::new(cx + 6.0, mouth_y),
                Pos2::new(cx + 12.0, mouth_y + 6.0),
            ],
            Stroke::new(3.0, ink),
        ),
    }

    if mood == Mood::Happy {
        let blush = Color32::from_rgb(240, 145, 145);
        painter.circle_filled(Pos2::new(cx - 27.0, head.y + 10.0), 4.0, blush);
        painter.circle_filled(Pos2::new(cx + 27.0, head.y + 10.0), 4.0, blush);
    }
}

fn draw_polyline(painter: &egui::Painter, points: &[Pos2], stroke: Stroke) {
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Mood Calc",
        options,
        Box::new(|_creation_context| Box::new(MoodCalc::default())),
    )
}
