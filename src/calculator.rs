use rand::random;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Happy,
    Thinking,
    Tired,
    Angry,
    Sad,
}

impl Mood {
    pub fn label(self) -> &'static str {
        match self {
            Self::Happy => "HAPPY",
            Self::Thinking => "THINKING",
            Self::Tired => "TIRED",
            Self::Angry => "ANGRY",
            Self::Sad => "SAD",
        }
    }

    pub fn color(self) -> egui::Color32 {
        match self {
            Self::Happy => egui::Color32::from_rgb(104, 255, 174),
            Self::Thinking => egui::Color32::from_rgb(94, 206, 255),
            Self::Tired => egui::Color32::from_rgb(255, 196, 92),
            Self::Angry => egui::Color32::from_rgb(255, 91, 112),
            Self::Sad => egui::Color32::from_rgb(157, 143, 255),
        }
    }

    fn after_calculation(expression: &str, result: f64) -> Self {
        let operators = expression
            .chars()
            .filter(|ch| "+-*/^".contains(*ch))
            .count();

        if operators >= 4 {
            Self::Angry
        } else if operators >= 2 {
            Self::Tired
        } else if result < 0.0 {
            Self::Sad
        } else {
            Self::Happy
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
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
    pub fn value(self) -> &'static str {
        match self {
            Self::Digit(value) => match value {
                '0' => "0",
                '1' => "1",
                '2' => "2",
                '3' => "3",
                '4' => "4",
                '5' => "5",
                '6' => "6",
                '7' => "7",
                '8' => "8",
                '9' => "9",
                _ => "",
            },
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Divide => "/",
            Self::Power => "^",
            Self::OpenParen => "(",
            Self::CloseParen => ")",
            Self::Decimal => ".",
            Self::Equals => "=",
            Self::Backspace => "DEL",
            Self::Clear => "C",
        }
    }

    pub fn label(self) -> String {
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

pub struct Calculator {
    pub expression: String,
    pub result: String,
    pub mood: Mood,
    pub message: String,
    pub just_calculated: bool,
    pub calculations: u32,
    pub dance_until: Option<f64>,
}

impl Default for Calculator {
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

impl Calculator {
    pub fn press(&mut self, action: KeyAction, now: f64) {
        match action {
            KeyAction::Clear => {
                *self = Self::default();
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
                self.message = "Editing... this is serious.".to_owned();
                self.dance_until = None;
            }

            KeyAction::Equals => self.calculate(now),

            _ => {
                let value = action.value();

                if self.just_calculated {
                    let is_operator = matches!(
                        action,
                        KeyAction::Add
                            | KeyAction::Subtract
                            | KeyAction::Multiply
                            | KeyAction::Divide
                            | KeyAction::Power
                    );

                    if self.result != "Error" && is_operator {
                        self.expression = self.result.clone();
                    } else {
                        self.expression.clear();
                    }

                    self.just_calculated = false;
                }

                self.expression.push_str(value);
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

                self.message = match self.mood {
                    Mood::Happy => "That was easy. I barely woke up.",
                    Mood::Thinking => "Let me think about that.",
                    Mood::Tired => "My brain needs a coffee.",
                    Mood::Angry => "I want to speak to the math manager.",
                    Mood::Sad => "A negative answer. Mood checks out.",
                }
                .to_owned();

                self.just_calculated = true;

                let should_dance =
                    self.calculations % 6 == 0 || random::<u8>() % 7 == 0;

                if should_dane() {
                    self.dance_until = Some(now + 3.2);
                    self.message = "Correct answer! Tiny dance break!".to_owned();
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

// Kept separate to make the celebration rule easy to adjust later.
fn should_dane() -> bool {
    true
}

pub fn format_number(value: f64) -> String {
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
