use crate::calculator::Mood;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use std::f32::consts::TAU;

pub struct Particle {
    pub position: Pos2,
    pub velocity: Vec2,
    pub color: Color32,
    pub life: f32,
    pub size: f32,
}

pub struct CharacterRenderer {
    pub particles: Vec<Particle>,
    pub last_emission: f64,
}

impl Default for CharacterRenderer {
    fn default() -> Self {
        Self {
            particles: Vec::new(),
            last_emission: 0.0,
        }
    }
}

impl CharacterRenderer {
    pub fn update(&mut self, time: f64, dancing: bool) {
        let delta = 0.016_f32;

        for particle in &mut self.particles {
            particle.life -= delta;
            particle.position += particle.velocity * delta * 60.0;
            particle.velocity.y += 0.08 * delta * 60.0;
            particle.velocity.x *= 0.992;
        }

        self.particles.retain(|particle| particle.life > 0.0);

        if dancing && time - self.last_emission > 0.07 {
            self.last_emission = time;
            self.emit_particles(time);
        }
    }

    fn emit_particles(&mut self, time: f64) {
        let colors = [
            Color32::from_rgb(255, 92, 139),
            Color32::from_rgb(73, 207, 255),
            Color32::from_rgb(255, 210, 87),
            Color32::from_rgb(133, 255, 164),
            Color32::from_rgb(177, 139, 255),
        ];

        for index in 0..4 {
            let angle = time as f32 * 4.0 + index as f32 * TAU / 4.0;
            let speed = 1.2 + (index % 2) as f32 * 0.6;

            self.particles.push(Particle {
                position: Pos2::new(140.0, 105.0),
                velocity: Vec2::new(angle.cos() * speed, angle.sin() * speed - 0.5),
                color: colors[index % colors.len()],
                life: 1.5,
                size: 3.0 + (index % 2) as f32 * 2.0,
            });
        }
    }

    pub fn draw(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        mood: Mood,
        dancing: bool,
        time: f64,
    ) {
        draw_stage(painter, rect, mood, dancing, time);

        for particle in &self.particles {
            let alpha = (particle.life / 1.5).clamp(0.0, 1.0);
            let color = particle.color.gamma_multiply(alpha);

            painter.circle_filled(particle.position, particle.size, color);
        }

        draw_character(painter, rect, mood, dancing, time);
    }
}

fn draw_stage(
    painter: &egui::Painter,
    rect: Rect,
    mood: Mood,
    dancing: bool,
    time: f64,
) {
    let gradient_top = Color32::from_rgb(30, 24, 61);
    let gradient_bottom = Color32::from_rgb(11, 17, 34);

    let steps = 28;

    for index in 0..steps {
        let t = index as f32 / (steps - 1) as f32;
        let color = blend_color(gradient_top, gradient_bottom, t);

        let y = rect.top() + rect.height() * t;
        let next_y =
            rect.top() + rect.height() * (index + 1) as f32 / steps as f32;

        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), y),
                Pos2::new(rect.right(), next_y + 1.0),
            ),
            0.0,
            color,
        );
    }

    let glow_center = Pos2::new(
        rect.center().x,
        rect.center().y - 12.0 + ((time as f32 * 1.8).sin() * 4.0),
    );

    for radius in [92.0_f32, 72.0, 52.0] {
        painter.circle_filled(
            glow_center,
            radius,
            mood
                .color()
                .gamma_multiply(if dancing { 0.07 } else { 0.035 }),
        );
    }

    let floor_y = rect.bottom() - 34.0;

    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(rect.left() + 15.0, floor_y),
            Pos2::new(rect.right() - 15.0, rect.bottom() - 8.0),
        ),
        16.0,
        Color32::from_rgb(18, 24, 43),
    );

    painter.line_segment(
        [
            Pos2::new(rect.left() + 22.0, floor_y),
            Pos2::new(rect.right() - 22.0, floor_y),
        ],
        Stroke::new(1.0, mood.color().gamma_multiply(0.35)),
    );

    for index in 0..5 {
        let x = rect.left() + 27.0 + index as f32 * 48.0;
        let y = rect.top()
            + 18.0
            + ((time as f32 * 2.0 + index as f32) % 8.0);

        painter.circle_filled(
            Pos2::new(x, y),
            2.2,
            Color32::from_rgb(255, 228, 147).gamma_multiply(0.55),
        );
    }
}

fn blend_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);

    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * (1.0 - t) + b.r() as f32 * t) as u8,
        (a.g() as f32 * (1.0 - t) + b.g() as f32 * t) as u8,
        (a.b() as f32 * (1.0 - t) + b.b() as f32 * t) as u8,
        (a.a() as f32 * (1.0 - t) + b.a() as f32 * t) as u8,
    )
}

fn draw_character(
    painter: &egui::Painter,
    rect: Rect,
    mood: Mood,
    dancing: bool,
    time: f64,
) {
    let cx = rect.center().x;
    let floor_y = rect.bottom() - 43.0;
    let t = time as f32;

    let bounce = if dancing {
        (t * 9.0).sin().abs() * 9.0
    } else {
        (t * 1.9).sin() * 1.8
    };

    let sway = if dancing {
        (t * 4.6).sin() * 5.0
    } else {
        (t * 1.1).sin() * 1.2
    };

    let breathing = (t * 2.3).sin() * 1.3;
    let body_y = floor_y - 93.0 - bounce;
    let head = Pos2::new(cx + sway, body_y - 72.0 - breathing);

    let skin = Color32::from_rgb(255, 202, 165);
    let skin_shadow = Color32::from_rgb(225, 151, 121);
    let hair = Color32::from_rgb(57, 37, 61);
    let hair_light = Color32::from_rgb(91, 57, 83);
    let ink = Color32::from_rgb(43, 34, 53);
    let shirt = Color32::from_rgb(92, 171, 255);
    let shirt_dark = Color32::from_rgb(53, 113, 194);
    let pants = Color32::from_rgb(67, 70, 125);
    let shoes = Color32::from_rgb(43, 42, 61);
    let white = Color32::from_rgb(255, 252, 247);

    let shadow_width = 92.0 - bounce * 1.8;

    painter.ellipse(
        Rect::from_center_size(
            Pos2::new(cx, floor_y + 4.0),
            Vec2::new(shadow_width, 13.0),
        ),
        Color32::from_black_alpha(80),
        Stroke::NONE,
    );

    let leg_spread = 18.0 + sway * 0.35;
    let kick = if dancing {
        (t * 9.0).sin() * 12.0
    } else {
        0.0
    };

    let left_knee = Pos2::new(cx - leg_spread, body_y + 35.0);
    let right_knee = Pos2::new(cx + leg_spread, body_y + 35.0);

    let left_foot = Pos2::new(
        cx - leg_spread + kick,
        floor_y - kick.abs() * 0.25,
    );

    let right_foot = Pos2::new(
        cx + leg_spread - kick,
        floor_y - kick.abs() * 0.25,
    );

    painter.line_segment(
        [left_knee, left_foot],
        Stroke::new(10.0, pants),
    );
    painter.line_segment(
        [right_knee, right_foot],
        Stroke::new(10.0, pants),
    );

    painter.line_segment(
        [left_foot, Pos2::new(left_foot.x - 10.0, left_foot.y)],
        Stroke::new(10.0, shoes),
    );

    painter.line_segment(
        [
            right_foot,
            Pos2::new(right_foot.x + 10.0, right_foot.y),
        ],
        Stroke::new(10.0, shoes),
    );

    let body_width = 70.0 + breathing;
    let body_rect = Rect::from_center_size(
        Pos2::new(cx + sway * 0.4, body_y),
        Vec2::new(body_width, 79.0),
    );

    painter.rect_filled(body_rect, 21.0, shirt);

    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(body_rect.right() - 17.0, body_rect.top() + 3.0),
            Pos2::new(body_rect.right() - 3.0, body_rect.bottom() - 4.0),
        ),
        8.0,
        shirt_dark.gamma_multiply(0.75),
    );

    painter.rect_stroke(
        body_rect,
        21.0,
        Stroke::new(2.0, Color32::from_rgb(154, 211, 255)),
    );

    painter.circle_filled(
        Pos2::new(cx + sway * 0.4, body_y + 1.0),
        9.0,
        Color32::from_rgb(255, 220, 103),
    );

    painter.circle_stroke(
        Pos2::new(cx + sway * 0.4, body_y + 1.0),
        9.0,
        Stroke::new(1.5, Color32::from_rgb(255, 245, 177)),
    );

    painter.rect_filled(
        Rect::from_center_size(
            Pos2::new(head.x, head.y + 38.0),
            Vec2::new(22.0, 24.0),
        ),
        7.0,
        skin_shadow,
    );

    let left_arm = Pos2::new(cx - 31.0 + sway * 0.3, body_y - 15.0);
    let right_arm = Pos2::new(cx + 31.0 + sway * 0.3, body_y - 15.0);

    let left_hand = if dancing {
        Pos2::new(
            cx - 66.0 + sway,
            body_y - 51.0 + (t * 9.0).sin() * 18.0,
        )
    } else {
        Pos2::new(cx - 55.0, body_y + 29.0)
    };

    let right_hand = if dancing {
        Pos2::new(
            cx + 66.0 + sway,
            body_y - 51.0 - (t * 9.0).sin() * 18.0,
        )
    } else {
        Pos2::new(cx + 55.0, body_y + 29.0)
    };

    painter.line_segment(
        [left_arm, left_hand],
        Stroke::new(10.0, skin),
    );
    painter.line_segment(
        [right_arm, right_hand],
        Stroke::new(10.0, skin),
    );

    painter.circle_filled(left_hand, 7.0, skin);
    painter.circle_filled(right_hand, 7.0, skin);

    painter.circle_filled(
        Pos2::new(head.x - 5.0, head.y + 4.0),
        46.0,
        hair,
    );

    painter.circle_filled(head, 43.0, skin);
    painter.circle_stroke(head, 43.0, Stroke::new(2.0, skin_shadow));

    painter.rect_filled(
        Rect::from_center_size(
            Pos2::new(head.x, head.y - 28.0),
            Vec2::new(61.0, 27.0),
        ),
        12.0,
        hair,
    );

    painter.circle_filled(
        Pos2::new(head.x - 28.0, head.y - 20.0),
        16.0,
        hair,
    );

    painter.circle_filled(
        Pos2::new(head.x + 28.0, head.y - 20.0),
        16.0,
        hair,
    );

    // A small hair highlight made from connected line segments.
    draw_polyline(
        painter,
        &[
            Pos2::new(head.x - 12.0, head.y - 37.0),
            Pos2::new(head.x - 3.0, head.y - 40.0),
            Pos2::new(head.x + 8.0, head.y - 38.0),
        ],
        Stroke::new(3.0, hair_light),
    );

    let eye_y = head.y - 2.0;
    let blink = time.rem_euclid(4.3) < 0.13;

    let pupil_shift = if mood == Mood::Thinking {
        3.0
    } else if mood == Mood::Angry {
        1.0
    } else {
        0.0
    };

    for eye_x in [head.x - 15.0, head.x + 15.0] {
        if blink {
            painter.line_segment(
                [
                    Pos2::new(eye_x - 6.0, eye_y),
                    Pos2::new(eye_x + 6.0, eye_y),
                ],
                Stroke::new(2.7, ink),
            );
        } else {
            painter.circle_filled(
                Pos2::new(eye_x, eye_y),
                if mood == Mood::Tired { 7.0 } else { 9.0 },
                white,
            );

            painter.circle_filled(
                Pos2::new(eye_x + pupil_shift, eye_y + 1.0),
                4.0,
                ink,
            );

            painter.circle_filled(
                Pos2::new(eye_x + pupil_shift - 1.2, eye_y - 1.2),
                1.2,
                white,
            );
        }
    }

    draw_brows(painter, head, mood, eye_y, ink);
    draw_mouth(painter, head, mood, dancing, time, ink);

    match mood {
        Mood::Happy => {
            painter.circle_filled(
                Pos2::new(head.x - 29.0, head.y + 12.0),
                5.0,
                Color32::from_rgb(255, 137, 151).gamma_multiply(0.75),
            );
            painter.circle_filled(
                Pos2::new(head.x + 29.0, head.y + 12.0),
                5.0,
                Color32::from_rgb(255, 137, 151).gamma_multiply(0.75),
            );
        }

        Mood::Thinking => {
            painter.circle_stroke(
                Pos2::new(head.x + 44.0, head.y - 43.0),
                10.0,
                Stroke::new(2.0, mood.color()),
            );
            painter.circle_filled(
                Pos2::new(head.x + 48.0, head.y - 50.0),
                2.5,
                mood.color(),
            );
        }

        Mood::Tired => {
            painter.line_segment(
                [
                    Pos2::new(head.x - 27.0, head.y - 19.0),
                    Pos2::new(head.x - 8.0, head.y - 16.0),
                ],
                Stroke::new(3.0, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(head.x + 8.0, head.y - 16.0),
                    Pos2::new(head.x + 27.0, head.y - 19.0),
                ],
                Stroke::new(3.0, ink),
            );
        }

        Mood::Angry => {
            let pulse = 0.5 + (t * 8.0).sin() * 0.5;

            painter.add(egui::Shape::rect(
                Rect::from_center_size(
                    Pos2::new(head.x, head.y - 51.0),
                    Vec2::new(48.0, 14.0),
                ),
                Stroke::new(
                    2.5,
                    mood
                        .color()
                        .gamma_multiply(0.6 + pulse * 0.4),
                ),
            ));
        }

        Mood::Sad => {
            painter.circle_filled(
                Pos2::new(head.x - 14.0, head.y + 13.0),
                4.0,
                Color32::from_rgb(108, 190, 255),
            );
            painter.circle_filled(
                Pos2::new(head.x + 14.0, head.y + 13.0),
                4.0,
                Color32::from_rgb(108, 190, 255),
            );
        }
    }
}

fn draw_brows(
    painter: &egui::Painter,
    head: Pos2,
    mood: Mood,
    eye_y: f32,
    ink: Color32,
) {
    match mood {
        Mood::Happy => {
            draw_polyline(
                painter,
                &[
                    Pos2::new(head.x - 24.0, eye_y - 10.0),
                    Pos2::new(head.x - 15.0, eye_y - 15.0),
                    Pos2::new(head.x - 7.0, eye_y - 11.0),
                ],
                Stroke::new(2.6, ink),
            );

            draw_polyline(
                painter,
                &[
                    Pos2::new(head.x + 7.0, eye_y - 11.0),
                    Pos2::new(head.x + 15.0, eye_y - 15.0),
                    Pos2::new(head.x + 24.0, eye_y - 10.0),
                ],
                Stroke::new(2.6, ink),
            );
        }

        Mood::Thinking => {
            painter.line_segment(
                [
                    Pos2::new(head.x - 25.0, eye_y - 12.0),
                    Pos2::new(head.x - 8.0, eye_y - 16.0),
                ],
                Stroke::new(3.0, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(head.x + 8.0, eye_y - 12.0),
                    Pos2::new(head.x + 25.0, eye_y - 13.0),
                ],
                Stroke::new(3.0, ink),
            );
        }

        Mood::Tired => {
            painter.line_segment(
                [
                    Pos2::new(head.x - 25.0, eye_y - 10.0),
                    Pos2::new(head.x - 8.0, eye_y - 12.0),
                ],
                Stroke::new(3.0, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(head.x + 8.0, eye_y - 12.0),
                    Pos2::new(head.x + 25.0, eye_y - 10.0),
                ],
                Stroke::new(3.0, ink),
            );
        }

        Mood::Angry => {
            painter.line_segment(
                [
                    Pos2::new(head.x - 26.0, eye_y - 15.0),
                    Pos2::new(head.x - 8.0, eye_y - 7.0),
                ],
                Stroke::new(3.6, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(head.x + 8.0, eye_y - 7.0),
                    Pos2::new(head.x + 26.0, eye_y - 15.0),
                ],
                Stroke::new(3.6, ink),
            );
        }

        Mood::Sad => {
            painter.line_segment(
                [
                    Pos2::new(head.x - 26.0, eye_y - 11.0),
                    Pos2::new(head.x - 8.0, eye_y - 17.0),
                ],
                Stroke::new(3.0, ink),
            );
            painter.line_segment(
                [
                    Pos2::new(head.x + 8.0, eye_y - 17.0),
                    Pos2::new(head.x + 26.0, eye_y - 11.0),
                ],
                Stroke::new(3.0, ink),
            );
        }
    }
}

fn draw_mouth(
    painter: &egui::Painter,
    head: Pos2,
    mood: Mood,
    dancing: bool,
    time: f64,
    ink: Color32,
) {
    let mouth_y = head.y + 20.0;
    let t = time as f32;

    match mood {
        Mood::Happy => {
            let smile = if dancing {
                10.0 + (t * 9.0).sin() * 2.0
            } else {
                8.0
            };

            draw_polyline(
                painter,
                &[
                    Pos2::new(head.x - 15.0, mouth_y),
                    Pos2::new(head.x - 8.0, mouth_y + smile * 0.7),
                    Pos2::new(head.x, mouth_y + smile),
                    Pos2::new(head.x + 8.0, mouth_y + smile * 0.7),
                    Pos2::new(head.x + 15.0, mouth_y),
                ],
                Stroke::new(3.0, ink),
            );
        }

        Mood::Thinking => {
            draw_polyline(
                painter,
                &[
                    Pos2::new(head.x - 13.0, mouth_y + 3.0),
                    Pos2::new(head.x - 5.0, mouth_y),
                    Pos2::new(head.x + 3.0, mouth_y + 4.0),
                    Pos2::new(head.x + 12.0, mouth_y + 1.0),
                ],
                Stroke::new(3.0, ink),
            );
        }

        Mood::Tired => {
            painter.line_segment(
                [
                    Pos2::new(head.x - 11.0, mouth_y + 3.0),
                    Pos2::new(head.x + 11.0, mouth_y + 3.0),
                ],
                Stroke::new(3.0, ink),
            );
        }

        Mood::Angry => {
            draw_polyline(
                painter,
                &[
                    Pos2::new(head.x - 13.0, mouth_y),
                    Pos2::new(head.x - 5.0, mouth_y + 5.0),
                    Pos2::new(head.x + 3.0, mouth_y),
                    Pos2::new(head.x + 12.0, mouth_y + 5.0),
                ],
                Stroke::new(3.0, ink),
            );
        }

        Mood::Sad => {
            draw_polyline(
                painter,
                &[
                    Pos2::new(head.x - 13.0, mouth_y + 7.0),
                    Pos2::new(head.x - 6.0, mouth_y),
                    Pos2::new(head.x + 6.0, mouth_y),
                    Pos2::new(head.x + 13.0, mouth_y + 7.0),
                ],
                Stroke::new(3.0, ink),
            );
        }
    }
}

fn draw_polyline(
    painter: &egui::Painter,
    points: &[Pos2],
    stroke: Stroke,
) {
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
}
