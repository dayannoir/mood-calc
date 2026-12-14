#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align2, Color32, FontId, Id, Key, Pos2, Rect, Sense, Stroke,
    TextureHandle, Vec2,
};
use std::time::Duration;

const REFERENCE_IMAGE: &[u8] = include_bytes!("../assets/mood_calc.png");

const ART_W: f32 = 2816.0_f32;
const ART_H: f32 = 1600.0_f32;

const BUTTON_COLUMNS: [(f32, f32); 4] = [
    (1231.0_f32, 1577.0_f32),
    (1604.0_f32, 1950.0_f32),
    (1978.0_f32, 2323.0_f32),
    (2351.0_f32, 2695.0_f32),
];

const BUTTON_ROWS: [(f32, f32); 5] = [
    (637.0_f32, 753.0_f32),
    (776.0_f32, 891.0_f32),
    (915.0_f32, 1030.0_f32),
    (1052.0_f32, 1168.0_f32),
    (1191.0_f32, 1307.0_f32),
];

const KEYPAD: [[KeyAction; 4]; 5] = [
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
        KeyAction::Power,
        KeyAction::Digit('0'),
        KeyAction::Decimal,
        KeyAction::Add,
    ],
];

#[derive(Clone, Copy, PartialEq, Eq)]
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
            Self::Happy => "HAPPY",
            Self::Thinking => "THINKING",
            Self::Tired => "TIRED",
            Self::Angry => "ANGRY",
            Self::Sad => "SAD",
        }
    }

    fn color(self) -> Color32 {
        match self {
            Self::Happy => Color32::from_rgb(97, 255, 190),
            Self::Thinking => Color32::from_rgb(102, 195, 255),
            Self::Tired => Color32::from_rgb(255, 200, 105),
            Self::Angry => Color32::from_rgb(255, 105, 125),
            Self::Sad => Color32::from_rgb(190, 151, 255),
        }
    }
}

#[derive(Clone, Copy)]
enum KeyAction {
    Digit(char),
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    OpenParen,
    CloseParen,
    Decimal,
    Equals,
    Backspace,
    Clear,
}

impl KeyAction {
    fn value(self) -> &'static str {
        match self {
            Self::Digit('0') => "0",
            Self::Digit('1') => "1",
            Self::Digit('2') => "2",
            Self::Digit('3') => "3",
            Self::Digit('4') => "4",
            Self::Digit('5') => "5",
            Self::Digit('6') => "6",
            Self::Digit('7') => "7",
            Self::Digit('8') => "8",
            Self::Digit('9') => "9",
            Self::Digit(_) => "",
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Divide => "/",
            Self::Power => "^",
            Self::OpenParen => "(",
            Self::CloseParen => ")",
            Self::Decimal => ".",
            Self::Equals | Self::Backspace | Self::Clear => "",
        }
    }

    fn is_operator(self) -> bool {
        matches!(
            self,
            Self::Add
                | Self::Subtract
                | Self::Multiply
                | Self::Divide
                | Self::Power
        )
    }

    fn label(self) -> String {
        match self {
            Self::Digit(value) => value.to_string(),
            Self::Add => "+".to_owned(),
            Self::Subtract => "−".to_owned(),
            Self::Multiply => "×".to_owned(),
            Self::Divide => "÷".to_owned(),
            Self::Power => "xʸ".to_owned(),
            Self::OpenParen => "(".to_owned(),
            Self::CloseParen => ")".to_owned(),
            Self::Decimal => ".".to_owned(),
            Self::Equals => "=".to_owned(),
            Self::Backspace => "⌫".to_owned(),
            Self::Clear => "C".to_owned(),
        }
    }
}

#[derive(Clone)]
struct Calculator {
    expression: String,
    result: String,
    mood: Mood,
    message: String,
    just_calculated: bool,
}

impl Default for Calculator {
    fn default() -> Self {
        Self {
            expression: "12*8+4".to_owned(),
            result: "100".to_owned(),
            mood: Mood::Happy,
            message: "I’m rooting for your next answer.".to_owned(),
            just_calculated: true,
        }
    }
}

impl Calculator {
    fn press(&mut self, action: KeyAction) {
        match action {
            KeyAction::Clear => {
                self.expression.clear();
                self.result = "0".to_owned();
                self.mood = Mood::Happy;
                self.message = "I’m rooting for your next answer.".to_owned();
                self.just_calculated = false;
            }

            KeyAction::Backspace => {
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
                self.message = "Let’s work through it together.".to_owned();
            }

            KeyAction::Equals => {
                self.calculate();
            }

            _ => {
                if self.just_calculated {
                    if self.result != "Error" && action.is_operator() {
                        self.expression = self.result.clone();
                    } else {
                        self.expression.clear();
                    }

                    self.just_calculated = false;
                }

                self.expression.push_str(action.value());
                self.result.clear();
                self.mood = Mood::Thinking;
                self.message = "Let’s work through it together.".to_owned();
            }
        }
    }

    fn calculate(&mut self) {
        if self.expression.trim().is_empty() {
            return;
        }

        let input = self.expression.clone();

        match meval::eval_str(&input) {
            Ok(value) if value.is_finite() => {
                self.result = format_number(value);

                let operators = input
                    .chars()
                    .filter(|ch| "+-*/^".contains(*ch))
                    .count();

                self.mood = if operators >= 4 {
                    Mood::Angry
                } else if operators >= 2 {
                    Mood::Tired
                } else if value < 0.0_f64 {
                    Mood::Sad
                } else {
                    Mood::Happy
                };

                self.message = match self.mood {
                    Mood::Happy => "That was easy. I barely woke up.",
                    Mood::Thinking => "Let’s work through it together.",
                    Mood::Tired => "My brain needs a coffee.",
                    Mood::Angry => "Math error. I blame the buttons.",
                    Mood::Sad => "A negative answer. Mood checks out.",
                }
                .to_owned();

                self.just_calculated = true;
            }

            _ => {
                self.result = "Error".to_owned();
                self.mood = Mood::Angry;
                self.message = "Math error. I blame the buttons.".to_owned();
                self.just_calculated = true;
            }
        }
    }
}

struct MoodCalc {
    background: Option<TextureHandle>,
    image_error: Option<String>,
    calculator: Calculator,
}

impl MoodCalc {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (background, image_error) =
            match image::load_from_memory(REFERENCE_IMAGE) {
                Ok(decoded) => {
                    let width = decoded.width();
                    let height = decoded.height();
                    let pixel_count = width as u64 * height as u64;

                    if width == 0 || height == 0 {
                        (
                            None,
                            Some("The artwork image has invalid dimensions.".to_owned()),
                        )
                    } else if pixel_count > 40_000_000_u64 {
                        (
                            None,
                            Some(
                                "The artwork image is too large. Save a smaller PNG."
                                    .to_owned(),
                            ),
                        )
                    } else {
                        let rgba = decoded.to_rgba8();
                        let color_image =
                            egui::ColorImage::from_rgba_unmultiplied(
                                [width as usize, height as usize],
                                rgba.as_raw(),
                            );

                        let texture = cc.egui_ctx.load_texture(
                            "mood-calc-reference",
                            color_image,
                            egui::TextureOptions::LINEAR,
                        );

                        (Some(texture), None)
                    }
                }

                Err(error) => (
                    None,
                    Some(format!(
                        "Artwork could not be decoded: {error}"
                    )),
                ),
            };

        Self {
            background,
            image_error,
            calculator: Calculator::default(),
        }
    }
}

impl eframe::App for MoodCalc {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        handle_keyboard(ctx, &mut self.calculator);

        let background = self.background.clone();
        let image_error = self.image_error.clone();
        let calculator_snapshot = self.calculator.clone();
        let mut clicked_action = None;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(8, 12, 26))
                    .inner_margin(egui::Margin::same(0.0_f32)),
            )
            .show(ctx, |ui| {
                let available = ui.available_size();
                let (canvas, _) =
                    ui.allocate_exact_size(available, Sense::hover());

                let painter = ui.painter().with_clip_rect(canvas);

                if let Some(texture) = &background {
                    painter.image(
                        texture.id(),
                        canvas,
                        Rect::from_min_max(
                            Pos2::new(0.0_f32, 0.0_f32),
                            Pos2::new(1.0_f32, 1.0_f32),
                        ),
                        Color32::WHITE,
                    );
                } else {
                    draw_fallback_background(
                        &painter,
                        canvas,
                        image_error.as_deref(),
                    );
                }

                draw_dynamic_content(
                    &painter,
                    background.as_ref(),
                    canvas,
                    &calculator_snapshot,
                );

                let scale = art_scale(canvas);

                for row in 0..5 {
                    for col in 0..4 {
                        let (x1, x2) = BUTTON_COLUMNS[col];
                        let (y1, y2) = BUTTON_ROWS[row];

                        let button_rect =
                            art_rect(canvas, [x1, y1, x2, y2]);

                        let response = ui.interact(
                            button_rect,
                            Id::new(("calculator-key", row, col)),
                            Sense::click(),
                        );

                        if response.hovered() {
                            painter.rect_filled(
                                button_rect.shrink(3.0_f32 * scale),
                                25.0_f32 * scale,
                                Color32::from_white_alpha(22),
                            );

                            painter.rect_stroke(
                                button_rect.shrink(2.0_f32 * scale),
                                25.0_f32 * scale,
                                Stroke::new(
                                    1.5_f32 * scale,
                                    Color32::from_white_alpha(90),
                                ),
                            );
                        }

                        if response.is_pointer_button_down_on() {
                            painter.rect_filled(
                                button_rect.shrink(3.0_f32 * scale),
                                25.0_f32 * scale,
                                Color32::from_black_alpha(38),
                            );
                        }

                        if response.clicked() {
                            clicked_action = Some(KEYPAD[row][col]);
                        }
                    }
                }

                let equals_rect =
                    art_rect(canvas, [1231.0_f32, 1330.0_f32, 2695.0_f32, 1465.0_f32]);

                let equals_response = ui.interact(
                    equals_rect,
                    Id::new("calculator-equals"),
                    Sense::click(),
                );

                if equals_response.hovered() {
                    painter.rect_filled(
                        equals_rect.shrink(4.0_f32 * scale),
                        30.0_f32 * scale,
                        Color32::from_white_alpha(24),
                    );

                    painter.rect_stroke(
                        equals_rect.shrink(3.0_f32 * scale),
                        30.0_f32 * scale,
                        Stroke::new(
                            1.5_f32 * scale,
                            Color32::from_white_alpha(100),
                        ),
                    );
                }

                if equals_response.is_pointer_button_down_on() {
                    painter.rect_filled(
                        equals_rect.shrink(4.0_f32 * scale),
                        30.0_f32 * scale,
                        Color32::from_black_alpha(42),
                    );
                }

                if equals_response.clicked() {
                    clicked_action = Some(KeyAction::Equals);
                }
            });

        if let Some(action) = clicked_action {
            self.calculator.press(action);
        }

        ctx.request_repaint_after(Duration::from_millis(40));
    }
}

fn draw_fallback_background(
    painter: &egui::Painter,
    canvas: Rect,
    image_error: Option<&str>,
) {
    let scale = art_scale(canvas);

    painter.rect_filled(
        canvas,
        0.0_f32,
        Color32::from_rgb(8, 12, 26),
    );

    draw_panel(
        painter,
        canvas,
        [60.0_f32, 260.0_f32, 1115.0_f32, 1518.0_f32],
        Color32::from_rgb(14, 19, 38),
        Color32::from_rgb(115, 98, 201),
        42.0_f32,
        3.0_f32,
    );

    draw_panel(
        painter,
        canvas,
        [1168.0_f32, 230.0_f32, 2752.0_f32, 1523.0_f32],
        Color32::from_rgb(14, 19, 38),
        Color32::from_rgb(64, 82, 127),
        42.0_f32,
        3.0_f32,
    );

    painter.text(
        art_pos(canvas, 186.0_f32, 105.0_f32),
        Align2::LEFT_CENTER,
        "✦",
        FontId::proportional(75.0_f32 * scale),
        Color32::from_rgb(98, 255, 190),
    );

    painter.text(
        art_pos(canvas, 185.0_f32, 105.0_f32),
        Align2::LEFT_CENTER,
        "MOOD CALC",
        FontId::proportional(66.0_f32 * scale),
        Color32::from_rgb(249, 242, 227),
    );

    painter.text(
        art_pos(canvas, 186.0_f32, 178.0_f32),
        Align2::LEFT_CENTER,
        "A calculator with emotional support",
        FontId::proportional(38.0_f32 * scale),
        Color32::from_rgb(199, 167, 232),
    );

    draw_panel(
        painter,
        canvas,
        [1227.0_f32, 278.0_f32, 2697.0_f32, 595.0_f32],
        Color32::from_rgb(28, 38, 65),
        Color32::from_rgb(48, 65, 103),
        36.0_f32,
        2.0_f32,
    );

    painter.text(
        art_pos(canvas, 1274.0_f32, 320.0_f32),
        Align2::LEFT_CENTER,
        "CURRENT EXPRESSION",
        FontId::proportional(32.0_f32 * scale),
        Color32::from_rgb(140, 194, 255),
    );

    painter.line_segment(
        [
            art_pos(canvas, 1273.0_f32, 443.0_f32),
            art_pos(canvas, 2650.0_f32, 443.0_f32),
        ],
        Stroke::new(
            2.0_f32 * scale,
            Color32::from_rgb(61, 77, 112),
        ),
    );

    draw_panel(
        painter,
        canvas,
        [121.0_f32, 1297.0_f32, 1054.0_f32, 1463.0_f32],
        Color32::from_rgb(31, 39, 68),
        Color32::from_rgb(145, 110, 213),
        36.0_f32,
        3.0_f32,
    );

    draw_fallback_mascot(painter, canvas);

    for row in 0..5 {
        for col in 0..4 {
            let (x1, x2) = BUTTON_COLUMNS[col];
            let (y1, y2) = BUTTON_ROWS[row];
            let rect = art_rect(canvas, [x1, y1, x2, y2]);

            draw_fallback_button(
                painter,
                rect,
                KEYPAD[row][col],
                scale,
            );
        }
    }

    draw_fallback_button(
        painter,
        art_rect(canvas, [1231.0_f32, 1330.0_f32, 2695.0_f32, 1465.0_f32]),
        KeyAction::Equals,
        scale,
    );

    if let Some(error) = image_error {
        let message = format!(
            "Artwork unavailable. Calculator still works. {error}"
        );

        draw_fitted_text(
            painter,
            &message,
            art_pos(canvas, 1225.0_f32, 610.0_f32),
            Align2::LEFT_CENTER,
            1460.0_f32 * scale,
            22.0_f32 * scale,
            Color32::from_rgb(255, 208, 132),
        );
    }
}

fn draw_fallback_mascot(painter: &egui::Painter, canvas: Rect) {
    let scale = art_scale(canvas);
    let head = art_pos(canvas, 585.0_f32, 825.0_f32);

    for (radius, alpha) in [
        (240.0_f32, 12_u8),
        (195.0_f32, 18_u8),
        (150.0_f32, 22_u8),
    ] {
        painter.circle_filled(
            head,
            radius * scale,
            Color32::from_rgba_unmultiplied(177, 139, 255, alpha),
        );
    }

    painter.rect_filled(
        art_rect(canvas, [395.0_f32, 960.0_f32, 780.0_f32, 1165.0_f32]),
        70.0_f32 * scale,
        Color32::from_rgb(69, 145, 226),
    );

    painter.circle_filled(
        Pos2::new(head.x, head.y - 15.0_f32 * scale),
        127.0_f32 * scale,
        Color32::from_rgb(58, 37, 67),
    );

    painter.circle_filled(
        Pos2::new(head.x, head.y + 10.0_f32 * scale),
        108.0_f32 * scale,
        Color32::from_rgb(255, 201, 166),
    );

    painter.rect_filled(
        Rect::from_center_size(
            Pos2::new(head.x, head.y - 62.0_f32 * scale),
            Vec2::new(210.0_f32 * scale, 92.0_f32 * scale),
        ),
        45.0_f32 * scale,
        Color32::from_rgb(58, 37, 67),
    );

    for eye_x in [
        head.x - 39.0_f32 * scale,
        head.x + 39.0_f32 * scale,
    ] {
        painter.circle_filled(
            Pos2::new(eye_x, head.y + 3.0_f32 * scale),
            23.0_f32 * scale,
            Color32::WHITE,
        );

        painter.circle_filled(
            Pos2::new(eye_x, head.y + 4.0_f32 * scale),
            12.0_f32 * scale,
            Color32::from_rgb(54, 75, 130),
        );

        painter.circle_filled(
            Pos2::new(
                eye_x - 3.0_f32 * scale,
                head.y - 1.0_f32 * scale,
            ),
            4.0_f32 * scale,
            Color32::WHITE,
        );
    }

    painter.line_segment(
        [
            Pos2::new(head.x - 26.0_f32 * scale, head.y + 59.0_f32 * scale),
            Pos2::new(head.x, head.y + 72.0_f32 * scale),
        ],
        Stroke::new(6.0_f32 * scale, Color32::from_rgb(92, 42, 64)),
    );

    painter.line_segment(
        [
            Pos2::new(head.x, head.y + 72.0_f32 * scale),
            Pos2::new(head.x + 26.0_f32 * scale, head.y + 59.0_f32 * scale),
        ],
        Stroke::new(6.0_f32 * scale, Color32::from_rgb(92, 42, 64)),
    );
}

fn draw_fallback_button(
    painter: &egui::Painter,
    rect: Rect,
    action: KeyAction,
    scale: f32,
) {
    let color = button_color(action);
    let label = action.label();

    painter.rect_filled(
        rect,
        24.0_f32 * scale,
        color.gamma_multiply(0.72_f32),
    );

    painter.rect_filled(
        rect.shrink(3.0_f32 * scale),
        22.0_f32 * scale,
        color,
    );

    painter.rect_stroke(
        rect.shrink(2.0_f32 * scale),
        22.0_f32 * scale,
        Stroke::new(
            2.0_f32 * scale,
            Color32::from_white_alpha(35),
        ),
    );

    let font_size = if matches!(action, KeyAction::Equals) {
        68.0_f32 * scale
    } else {
        55.0_f32 * scale
    };

    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(font_size),
        Color32::from_rgb(255, 245, 226),
    );
}

fn button_color(action: KeyAction) -> Color32 {
    match action {
        KeyAction::Clear => Color32::from_rgb(165, 72, 91),
        KeyAction::Backspace => Color32::from_rgb(52, 61, 88),
        KeyAction::Equals => Color32::from_rgb(222, 151, 55),

        KeyAction::Add
        | KeyAction::Subtract
        | KeyAction::Multiply
        | KeyAction::Divide
        | KeyAction::Power
        | KeyAction::OpenParen
        | KeyAction::CloseParen => Color32::from_rgb(36, 139, 184),

        _ => Color32::from_rgb(50, 60, 87),
    }
}

fn draw_dynamic_content(
    painter: &egui::Painter,
    background: Option<&TextureHandle>,
    canvas: Rect,
    calculator: &Calculator,
) {
    let scale = art_scale(canvas);

    if let Some(texture) = background {
        let texture_id = texture.id();

        paint_patch(
            painter,
            texture_id,
            canvas,
            [1252.0_f32, 350.0_f32, 2290.0_f32, 423.0_f32],
            [1640.0_f32, 350.0_f32, 2678.0_f32, 423.0_f32],
        );

        paint_patch(
            painter,
            texture_id,
            canvas,
            [2398.0_f32, 458.0_f32, 2680.0_f32, 573.0_f32],
            [1760.0_f32, 458.0_f32, 2042.0_f32, 573.0_f32],
        );
    }

    let expression = if calculator.expression.is_empty() {
        "0".to_owned()
    } else {
        pretty_expression(&calculator.expression)
    };

    let expression_area =
        art_rect(canvas, [1267.0_f32, 350.0_f32, 2275.0_f32, 423.0_f32]);

    draw_fitted_text(
        painter,
        &expression,
        art_pos(canvas, 1274.0_f32, 388.0_f32),
        Align2::LEFT_CENTER,
        expression_area.width() - 18.0_f32 * scale,
        60.0_f32 * scale,
        Color32::from_rgb(160, 211, 255),
    );

    let result_text = if calculator.result.is_empty() {
        "—"
    } else {
        calculator.result.as_str()
    };

    let result_area =
        art_rect(canvas, [2415.0_f32, 464.0_f32, 2660.0_f32, 565.0_f32]);

    draw_fitted_text(
        painter,
        result_text,
        art_pos(canvas, 2647.0_f32, 529.0_f32),
        Align2::RIGHT_CENTER,
        result_area.width(),
        104.0_f32 * scale,
        Color32::from_rgb(255, 244, 218),
    );

    let message_rect =
        art_rect(canvas, [250.0_f32, 1335.0_f32, 1042.0_f32, 1424.0_f32]);

    painter.rect_filled(
        message_rect,
        18.0_f32 * scale,
        Color32::from_rgb(31, 39, 68),
    );

    draw_fitted_text(
        painter,
        &calculator.message,
        art_pos(canvas, 263.0_f32, 1382.0_f32),
        Align2::LEFT_CENTER,
        message_rect.width() - 24.0_f32 * scale,
        43.0_f32 * scale,
        Color32::from_rgb(255, 211, 145),
    );

    let top_badge_fill =
        art_rect(canvas, [2557.0_f32, 104.0_f32, 2725.0_f32, 157.0_f32]);

    painter.rect_filled(
        top_badge_fill,
        18.0_f32 * scale,
        Color32::from_rgb(10, 16, 30),
    );

    painter.circle_filled(
        art_pos(canvas, 2528.0_f32, 131.0_f32),
        14.0_f32 * scale,
        calculator.mood.color(),
    );

    painter.rect_stroke(
        art_rect(canvas, [2499.0_f32, 95.0_f32, 2737.0_f32, 167.0_f32]),
        36.0_f32 * scale,
        Stroke::new(3.0_f32 * scale, calculator.mood.color()),
    );

    draw_fitted_text(
        painter,
        calculator.mood.label(),
        art_pos(canvas, 2562.0_f32, 131.0_f32),
        Align2::LEFT_CENTER,
        top_badge_fill.width() - 8.0_f32 * scale,
        33.0_f32 * scale,
        calculator.mood.color(),
    );

    let inner_badge_fill =
        art_rect(canvas, [546.0_f32, 336.0_f32, 687.0_f32, 381.0_f32]);

    painter.rect_filled(
        inner_badge_fill,
        10.0_f32 * scale,
        Color32::from_rgb(26, 20, 48),
    );

    painter.rect_stroke(
        art_rect(canvas, [469.0_f32, 323.0_f32, 701.0_f32, 394.0_f32]),
        36.0_f32 * scale,
        Stroke::new(
            3.0_f32 * scale,
            calculator.mood.color().gamma_multiply(0.9_f32),
        ),
    );

    draw_fitted_text(
        painter,
        calculator.mood.label(),
        art_pos(canvas, 550.0_f32, 359.0_f32),
        Align2::LEFT_CENTER,
        inner_badge_fill.width() - 7.0_f32 * scale,
        32.0_f32 * scale,
        calculator.mood.color(),
    );
}

fn paint_patch(
    painter: &egui::Painter,
    texture_id: egui::TextureId,
    canvas: Rect,
    destination: [f32; 4],
    source: [f32; 4],
) {
    let destination_rect = art_rect(canvas, destination);

    let uv = Rect::from_min_max(
        Pos2::new(source[0] / ART_W, source[1] / ART_H),
        Pos2::new(source[2] / ART_W, source[3] / ART_H),
    );

    painter.image(texture_id, destination_rect, uv, Color32::WHITE);
}

fn draw_panel(
    painter: &egui::Painter,
    canvas: Rect,
    coords: [f32; 4],
    fill: Color32,
    border: Color32,
    radius: f32,
    border_width: f32,
) {
    let scale = art_scale(canvas);
    let rect = art_rect(canvas, coords);

    painter.rect_filled(rect, radius * scale, fill);
    painter.rect_stroke(
        rect,
        radius * scale,
        Stroke::new(border_width * scale, border),
    );
}

fn draw_fitted_text(
    painter: &egui::Painter,
    text: &str,
    position: Pos2,
    alignment: Align2,
    max_width: f32,
    base_size: f32,
    color: Color32,
) {
    let measured = painter.layout_no_wrap(
        text.to_owned(),
        FontId::proportional(base_size),
        color,
    );

    let measured_width = measured.size().x;

    let font_size = if measured_width > max_width && measured_width > 0.0_f32 {
        base_size * max_width / measured_width
    } else {
        base_size
    };

    painter.text(
        position,
        alignment,
        text,
        FontId::proportional(font_size.max(8.0_f32)),
        color,
    );
}

fn art_scale(canvas: Rect) -> f32 {
    (canvas.width() / ART_W).min(canvas.height() / ART_H)
}

fn art_rect(canvas: Rect, values: [f32; 4]) -> Rect {
    let scale_x = canvas.width() / ART_W;
    let scale_y = canvas.height() / ART_H;

    Rect::from_min_max(
        Pos2::new(
            canvas.left() + values[0] * scale_x,
            canvas.top() + values[1] * scale_y,
        ),
        Pos2::new(
            canvas.left() + values[2] * scale_x,
            canvas.top() + values[3] * scale_y,
        ),
    )
}

fn art_pos(canvas: Rect, x: f32, y: f32) -> Pos2 {
    Pos2::new(
        canvas.left() + x * canvas.width() / ART_W,
        canvas.top() + y * canvas.height() / ART_H,
    )
}

fn pretty_expression(expression: &str) -> String {
    expression
        .replace('*', " × ")
        .replace('/', " ÷ ")
        .replace('+', " + ")
        .replace('-', " − ")
        .replace('^', " ^ ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_number(value: f64) -> String {
    if value == 0.0_f64 {
        return "0".to_owned();
    }

    if value.abs() >= 1_000_000_000_000.0_f64
        || value.abs() < 0.000_000_1_f64
    {
        return format!("{:.5e}", value);
    }

    if value.fract() == 0.0_f64 {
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

fn handle_keyboard(ctx: &egui::Context, calculator: &mut Calculator) {
    let events = ctx.input(|input| input.events.clone());

    for event in events {
        let action = match event {
            egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } => {
                let shifted_action = match (key, modifiers.shift) {
                    (Key::Num8, true) => Some(KeyAction::Multiply),
                    (Key::Num9, true) => Some(KeyAction::OpenParen),
                    (Key::Num0, true) => Some(KeyAction::CloseParen),
                    (Key::Num6, true) => Some(KeyAction::Power),
                    _ => None,
                };

                shifted_action.or_else(|| key_to_action(key))
            }

            _ => None,
        };

        if let Some(action) = action {
            calculator.press(action);
        }
    }
}

fn key_to_action(key: Key) -> Option<KeyAction> {
    match key {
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

        Key::OpenBracket => Some(KeyAction::OpenParen),
        Key::CloseBracket => Some(KeyAction::CloseParen),

        Key::Enter | Key::Equals => Some(KeyAction::Equals),
        Key::Backspace => Some(KeyAction::Backspace),
        Key::Delete | Key::Escape => Some(KeyAction::Clear),

        _ => None,
    }
}

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1408.0_f32, 800.0_f32])
            .with_min_inner_size([1126.0_f32, 640.0_f32]),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Mood Calc",
        options,
        Box::new(|cc| Box::new(MoodCalc::new(cc))),
    );

    if let Err(error) = result {
        let message = format!("Mood Calc failed to start:\n{error}");

        let log_path = std::env::temp_dir()
            .join("mood_calc_startup_error.txt");

        let _ = std::fs::write(log_path, &message);

        #[cfg(debug_assertions)]
        eprintln!("{message}");
    }
}
