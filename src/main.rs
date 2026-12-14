#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align2, Color32, FontId, Id, Key, Pos2, Rect, Sense, Stroke, TextureHandle,
};
use std::time::Duration;

const ART_W: f32 = 2816.0;
const ART_H: f32 = 1600.0;

const BUTTON_COLUMNS: [(f32, f32); 4] = [
    (1231.0, 1577.0),
    (1604.0, 1950.0),
    (1978.0, 2323.0),
    (2351.0, 2695.0),
];

const BUTTON_ROWS: [(f32, f32); 5] = [
    (637.0, 753.0),
    (776.0, 891.0),
    (915.0, 1030.0),
    (1052.0, 1168.0),
    (1191.0, 1307.0),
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
}

#[derive(Clone)]
struct Calculator {
    expression: String,
    result: String,
    mood: Mood,
    message: String,
    just_calculated: bool,
    calculations: u32,
}

impl Default for Calculator {
    fn default() -> Self {
        Self {
            // این مقدار با متن نمونهٔ داخل تصویر هماهنگ است.
            expression: "12*8+4".to_owned(),
            result: "100".to_owned(),
            mood: Mood::Happy,
            message: "I’m rooting for your next answer.".to_owned(),
            just_calculated: true,
            calculations: 1,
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

            KeyAction::Equals => self.calculate(),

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
                self.calculations += 1;
                self.result = format_number(value);

                let operators = input
                    .chars()
                    .filter(|ch| "+-*/^".contains(*ch))
                    .count();

                self.mood = if operators >= 4 {
                    Mood::Angry
                } else if operators >= 2 {
                    Mood::Tired
                } else if value < 0.0 {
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
    background: TextureHandle,
    calculator: Calculator,
}

impl MoodCalc {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let bytes = include_bytes!("../assets/mood_calc.png");

        let decoded = image::load_from_memory(bytes)
            .expect("Could not load assets/mood_calc.png")
            .to_rgba8();

        let size = [decoded.width() as usize, decoded.height() as usize];
        let color_image =
            egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());

        let background = cc.egui_ctx.load_texture(
            "mood-calc-reference",
            color_image,
            egui::TextureOptions::LINEAR,
        );

        Self {
            background,
            calculator: Calculator::default(),
        }
    }
}

impl eframe::App for MoodCalc {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        handle_keyboard(ctx, &mut self.calculator);

        let background = self.background.clone();
        let visible_calculator = self.calculator.clone();
        let mut clicked_action = None;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(8, 12, 26))
                    .inner_margin(egui::Margin::same(0.0_f32)),
            )
            .show(ctx, |ui| {
                let available = ui.available_size();
                let (canvas, _) = ui.allocate_exact_size(available, Sense::hover());

                let painter = ui.painter().with_clip_rect(canvas);

                painter.image(
                    background.id(),
                    canvas,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0_f32, 1.0_f32)),
                    Color32::WHITE,
                );

                draw_dynamic_content(
                    &painter,
                    &background,
                    canvas,
                    &visible_calculator,
                );

                let scale = (canvas.width() / ART_W)
                    .min(canvas.height() / ART_H);

                for row in 0..5 {
                    for col in 0..4 {
                        let (x1, x2) = BUTTON_COLUMNS[col];
                        let (y1, y2) = BUTTON_ROWS[row];
                        let button_rect = art_rect(canvas, [x1, y1, x2, y2]);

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

                // دکمهٔ پهنِ مساوی در پایین صفحه
                let equals_rect =
                    art_rect(canvas, [1231.0, 1330.0, 2695.0, 1465.0]);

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

fn draw_dynamic_content(
    painter: &egui::Painter,
    texture: &TextureHandle,
    canvas: Rect,
    calculator: &Calculator,
) {
    let scale = (canvas.width() / ART_W).min(canvas.height() / ART_H);
    let texture_id = texture.id();

    // از قسمت خالی خود تصویر برای پوشاندن عبارت نمونه استفاده می‌شود.
    // به این ترتیب ظاهر پنل حفظ می‌شود و عبارت واقعی روی آن رسم می‌شود.
    paint_patch(
        painter,
        texture_id,
        canvas,
        [1252.0, 350.0, 2290.0, 423.0],
        [1640.0, 350.0, 2678.0, 423.0],
    );

    let expression = pretty_expression(&calculator.expression);
    let expression_area = art_rect(canvas, [1267.0, 350.0, 2275.0, 423.0]);

    draw_fitted_text(
        painter,
        &expression,
        art_pos(canvas, 1274.0, 388.0),
        Align2::LEFT_CENTER,
        expression_area.width() - 18.0_f32 * scale,
        60.0_f32 * scale,
        Color32::from_rgb(160, 211, 255),
    );

    // پوشاندن جواب ثابت «100» داخل تصویر
    paint_patch(
        painter,
        texture_id,
        canvas,
        [2398.0, 458.0, 2680.0, 573.0],
        [1760.0, 458.0, 2042.0, 573.0],
    );

    let result_text = if calculator.result.is_empty() {
        "—"
    } else {
        calculator.result.as_str()
    };

    let result_area = art_rect(canvas, [2415.0, 464.0, 2660.0, 565.0]);

    draw_fitted_text(
        painter,
        result_text,
        art_pos(canvas, 2647.0, 529.0),
        Align2::RIGHT_CENTER,
        result_area.width(),
        104.0_f32 * scale,
        Color32::from_rgb(255, 244, 218),
    );

    // پیام داخل کارت سمت چپ
    let message_rect = art_rect(canvas, [250.0, 1334.0, 1041.0, 1428.0]);

    painter.rect_filled(
        message_rect,
        0.0_f32,
        Color32::from_rgb(31, 42, 69),
    );

    draw_fitted_text(
        painter,
        &calculator.message,
        art_pos(canvas, 263.0, 1382.0),
        Align2::LEFT_CENTER,
        message_rect.width() - 24.0_f32 * scale,
        43.0_f32 * scale,
        Color32::from_rgb(255, 211, 145),
    );

    // برچسب وضعیت بالا سمت راست
    let top_badge_text = art_rect(canvas, [2557.0, 104.0, 2725.0, 157.0]);

    painter.rect_filled(
        top_badge_text,
        8.0_f32 * scale,
        Color32::from_rgb(10, 16, 30),
    );

    painter.circle_filled(
        art_pos(canvas, 2528.0, 131.0),
        14.0_f32 * scale,
        calculator.mood.color(),
    );

    painter.rect_stroke(
        art_rect(canvas, [2499.0, 95.0, 2737.0, 167.0]),
        36.0_f32 * scale,
        Stroke::new(3.0_f32 * scale, calculator.mood.color()),
    );

    draw_fitted_text(
        painter,
        calculator.mood.label(),
        art_pos(canvas, 2562.0, 131.0),
        Align2::LEFT_CENTER,
        top_badge_text.width() - 8.0_f32 * scale,
        33.0_f32 * scale,
        calculator.mood.color(),
    );

    // برچسب حال‌وهوای داخل پنل کاراکتر
    let inner_badge_text = art_rect(canvas, [546.0, 336.0, 687.0, 381.0]);

    painter.rect_filled(
        inner_badge_text,
        0.0_f32,
        Color32::from_rgb(26, 20, 48),
    );

    painter.rect_stroke(
        art_rect(canvas, [469.0, 323.0, 701.0, 394.0]),
        36.0_f32 * scale,
        Stroke::new(
            3.0_f32 * scale,
            calculator.mood.color().gamma_multiply(0.9_f32),
        ),
    );

    draw_fitted_text(
        painter,
        calculator.mood.label(),
        art_pos(canvas, 550.0, 359.0),
        Align2::LEFT_CENTER,
        inner_badge_text.width() - 7.0_f32 * scale,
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

    painter.image(
        texture_id,
        destination_rect,
        uv,
        Color32::WHITE,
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
    if expression.is_empty() {
        return "0".to_owned();
    }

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

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1408.0, 800.0])
            .with_min_inner_size([1126.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Mood Calc",
        options,
        Box::new(|cc| Box::new(MoodCalc::new(cc))),
    )
}
