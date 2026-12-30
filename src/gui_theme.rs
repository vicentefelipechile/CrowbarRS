// CrowbarRS custom theme and hand-painted widgets.
//
// Everything here is drawn from scratch on top of egui's painter so the
// application does not inherit egui's stock widget look (rounded gray
// buttons, default checkboxes, combo boxes, spinners, etc.).

fn f_reg(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Proportional)
}
fn f_med(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("medium".into()))
}
fn f_semi(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("semibold".into()))
}
fn f_bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("bold".into()))
}
fn f_mono(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Monospace)
}

fn alpha(c: egui::Color32, a: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn mix(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn is_icon_char(c: char) -> bool {
    ('\u{E000}'..='\u{F8FF}').contains(&c)
}

/// Lay out text mixing regular Inter runs with explicit Phosphor icon runs
/// (any Private Use Area character is rendered with the icon font).
fn mixed_galley(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    color: egui::Color32,
    spacing: f32,
) -> std::sync::Arc<egui::Galley> {
    let icon_font = egui::FontId::new(font.size, egui::FontFamily::Name("icons".into()));
    let mut job = egui::text::LayoutJob::default();
    let mut run = String::new();
    let mut run_is_icon = false;
    let mut first = true;
    for c in text.chars() {
        let icon = is_icon_char(c);
        if first {
            run_is_icon = icon;
            first = false;
        } else if icon != run_is_icon {
            job.append(
                &run,
                0.0,
                egui::TextFormat {
                    font_id: if run_is_icon { icon_font.clone() } else { font.clone() },
                    color,
                    extra_letter_spacing: if run_is_icon { 0.0 } else { spacing },
                    valign: egui::Align::Center,
                    ..Default::default()
                },
            );
            run.clear();
            run_is_icon = icon;
        }
        run.push(c);
    }
    if !run.is_empty() {
        job.append(
            &run,
            0.0,
            egui::TextFormat {
                font_id: if run_is_icon { icon_font } else { font },
                color,
                extra_letter_spacing: if run_is_icon { 0.0 } else { spacing },
                valign: egui::Align::Center,
                ..Default::default()
            },
        );
    }
    ui.fonts(|f| f.layout_job(job))
}

/// Draw a layout job with custom letter spacing and font.
fn spaced_galley(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    color: egui::Color32,
    spacing: f32,
) -> std::sync::Arc<egui::Galley> {
    mixed_galley(ui, text, font, color, spacing)
}

// ------------------------------------------------------------------ buttons

#[derive(Clone, Copy, PartialEq, Eq)]
enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

fn button_paint(
    ui: &mut egui::Ui,
    text: &str,
    kind: BtnKind,
    enabled: bool,
    width: Option<f32>,
    height: f32,
    click_sound: bool,
) -> egui::Response {
    let enabled = enabled && ui.is_enabled();
    let font = match kind {
        BtnKind::Primary => f_semi(13.5),
        _ => f_med(12.8),
    };
    let pad_x = match kind {
        BtnKind::Primary => 18.0,
        _ => 12.0,
    };
    let measure = mixed_galley(ui, text, font.clone(), egui::Color32::WHITE, 0.0);
    let min_w = match kind {
        BtnKind::Primary => 160.0,
        _ => 0.0,
    };
    let w = width
        .unwrap_or_else(|| (measure.size().x + pad_x * 2.0).max(min_w))
        .ceil();
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, height), sense);
    let hovered = enabled && resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let pressed = enabled && resp.is_pointer_button_down_on();
    let id = ui.id().with((
        "rsbtn",
        text,
        rect.left().round() as i32,
        rect.top().round() as i32,
    ));
    let hover_t = ui.ctx().animate_bool_with_time(id, hovered, 0.09);
    let pressed_off = if pressed { egui::vec2(0.0, 1.0) } else { egui::vec2(0.0, 0.0) };
    let rect = rect.translate(pressed_off);
    let rounding = egui::Rounding::same(match kind {
        BtnKind::Primary => 8.0,
        _ => 6.0,
    });
    let (fg, fill, stroke_col) = match kind {
        BtnKind::Primary => {
            if !enabled {
                (TEXT_DIM, mix(ACCENT, BG_CARD, 0.72), egui::Color32::TRANSPARENT)
            } else if pressed {
                (egui::Color32::from_rgb(28, 14, 4), ACCENT, egui::Color32::TRANSPARENT)
            } else {
                (
                    egui::Color32::from_rgb(24, 12, 3),
                    mix(ACCENT, ACCENT_HI, hover_t),
                    egui::Color32::TRANSPARENT,
                )
            }
        }
        BtnKind::Secondary => {
            if !enabled {
                (TEXT_DIM, BG_CARD, BORDER)
            } else {
                (
                    mix(TEXT_MAIN, egui::Color32::WHITE, hover_t),
                    if pressed {
                        BG_CARD_TOP
                    } else {
                        mix(BG_CARD_TOP, egui::Color32::from_rgb(34, 45, 62), hover_t)
                    },
                    if hovered { BORDER_HI } else { BORDER },
                )
            }
        }
        BtnKind::Ghost => {
            let c = if hovered { TEXT_MAIN } else { TEXT_MUTED };
            (
                if !enabled { TEXT_DIM } else { c },
                if hovered { BG_CARD_TOP } else { egui::Color32::TRANSPARENT },
                egui::Color32::TRANSPARENT,
            )
        }
        BtnKind::Danger => {
            if !enabled {
                (TEXT_DIM, BG_CARD, BORDER)
            } else {
                (
                    mix(TEXT_ERR, egui::Color32::WHITE, hover_t * 0.2),
                    if hovered {
                        egui::Color32::from_rgb(72, 28, 34)
                    } else {
                        egui::Color32::from_rgb(44, 24, 28)
                    },
                    egui::Color32::TRANSPARENT,
                )
            }
        }
    };
    let galley = mixed_galley(ui, text, font, fg, 0.0);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect(rect, rounding, fill, egui::Stroke::new(1.0_f32, stroke_col));
        let text_pos = egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        );
        painter.galley(text_pos, galley, fg);
    }
    let clicked = resp.clicked() && enabled;
    if clicked && click_sound {
        sound::play(Sfx::Select);
    }
    resp
}

fn rs_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let text = text.into();
    button_paint(ui, &text, BtnKind::Secondary, true, None, 30.0, true)
}

fn rs_button_sized(ui: &mut egui::Ui, text: impl Into<String>, w: f32, h: f32) -> egui::Response {
    let text = text.into();
    button_paint(ui, &text, BtnKind::Secondary, true, Some(w), h, true)
}

fn rs_small_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let text = text.into();
    button_paint(ui, &text, BtnKind::Ghost, true, None, 25.0, true)
}

fn rs_small_button_enabled(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    enabled: bool,
) -> bool {
    let text = text.into();
    button_paint(ui, &text, BtnKind::Ghost, enabled, None, 25.0, true).clicked() && enabled
}

fn rs_danger_button(ui: &mut egui::Ui, text: impl Into<String>, enabled: bool) -> egui::Response {
    let text = text.into();
    button_paint(ui, &text, BtnKind::Danger, enabled, None, 30.0, true)
}

fn rs_primary_text(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    button_paint(ui, text, BtnKind::Primary, enabled, None, 38.0, false).clicked()
}

// --------------------------------------------------------------- checkboxes

fn rs_checkbox(ui: &mut egui::Ui, checked: &mut bool, label: &str) -> bool {
    if !ui.is_enabled() {
        let font = f_med(12.8);
        let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, TEXT_DIM));
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(25.0 + galley.size().x, 24.0),
            egui::Sense::hover(),
        );
        let bx = egui::Rect::from_min_size(
            egui::pos2(rect.left(), rect.center().y - 8.5),
            egui::vec2(17.0, 17.0),
        );
        ui.painter()
            .rect(bx, egui::Rounding::same(4.5), BG_FIELD, egui::Stroke::new(1.0_f32, BORDER));
        ui.painter().galley(
            egui::pos2(rect.left() + 25.0, rect.center().y - galley.size().y * 0.5),
            galley,
            TEXT_DIM,
        );
        return false;
    }
    let font = f_med(12.8);
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, TEXT_MAIN));
    let box_sz = 17.0;
    let gap = 8.0;
    let w = box_sz + gap + galley.size().x;
    let h = 24.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let id = ui.id().with((
        "chk",
        label,
        rect.left().round() as i32,
        rect.top().round() as i32,
    ));
    let hover_t = ui.ctx().animate_bool_with_time(id, resp.hovered(), 0.1);
    let bx = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - box_sz * 0.5),
        egui::vec2(box_sz, box_sz),
    );
    let fill = if *checked {
        mix(ACCENT, ACCENT_HI, hover_t * 0.5)
    } else {
        mix(BG_FIELD, BG_CARD_TOP, hover_t)
    };
    let stroke_col = if *checked {
        ACCENT_HI
    } else {
        mix(BORDER_HI, ACCENT, hover_t * 0.75)
    };
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect(bx, egui::Rounding::same(4.5), fill, egui::Stroke::new(1.2_f32, stroke_col));
        if *checked {
            let ink = egui::Color32::from_rgb(24, 12, 3);
            let s = egui::Stroke::new(2.0_f32, ink);
            p.line_segment(
                [bx.left_top() + egui::vec2(3.8, 8.9), bx.left_top() + egui::vec2(7.2, 12.2)],
                s,
            );
            p.line_segment(
                [bx.left_top() + egui::vec2(7.2, 12.2), bx.left_top() + egui::vec2(13.1, 5.4)],
                s,
            );
        }
        let text_x = rect.left() + box_sz + gap;
        let tc = if resp.hovered() { egui::Color32::WHITE } else { TEXT_MAIN };
        let g = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), f_med(12.8), tc));
        ui.painter().galley(
            egui::pos2(text_x, rect.center().y - g.size().y * 0.5),
            g,
            tc,
        );
    }
    if resp.clicked() {
        *checked = !*checked;
        sound::play(Sfx::Select);
        return true;
    }
    false
}

fn rs_selectable(ui: &mut egui::Ui, selected: bool, text: impl Into<String>) -> bool {
    let text = text.into();
    let galley = ui.fonts(|f| f.layout_no_wrap(text.clone(), f_med(12.8), TEXT_MAIN));
    let w = galley.size().x + 22.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 28.0), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let id = ui.id().with((
        "rssel",
        text.as_str(),
        rect.left().round() as i32,
        rect.top().round() as i32,
    ));
    let hover_t = ui.ctx().animate_bool_with_time(id, resp.hovered(), 0.09);
    let fill = if selected {
        BG_CARD_TOP
    } else if hover_t > 0.01 {
        mix(BG_CARD, BG_CARD_TOP, hover_t)
    } else {
        BG_CARD
    };
    let fg = if selected {
        egui::Color32::WHITE
    } else {
        mix(TEXT_MUTED, TEXT_MAIN, hover_t)
    };
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(rect, egui::Rounding::same(6.0), fill);
        let g = ui.fonts(|f| f.layout_no_wrap(text.clone(), f_med(12.8), fg));
        p.galley(
            egui::pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5),
            g,
            fg,
        );
    }
    if resp.clicked() {
        sound::play(Sfx::Select);
        return true;
    }
    false
}

// ------------------------------------------------------------- text fields

fn rs_singleline_styled(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    width: f32,
) -> egui::Response {
    let frame = egui::Frame::none()
        .fill(BG_FIELD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .rounding(egui::Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(9.0, 6.0));
    let out = frame.show(ui, |ui| {
        ui.set_width((width - 18.0).max(24.0));
        ui.add(
            egui::TextEdit::singleline(value)
                .frame(false)
                .hint_text(egui::RichText::new(hint).font(f_reg(12.5)).color(TEXT_DIM))
                .desired_width(f32::INFINITY)
                .font(f_reg(13.0))
                .text_color(TEXT_MAIN)
                .margin(egui::Margin::ZERO),
        )
    });
    let rect = out.response.rect;
    let focused = out.inner.has_focus();
    let hovered = out.response.hovered();
    if focused {
        ui.painter().rect_stroke(
            rect,
            egui::Rounding::same(6.0),
            egui::Stroke::new(1.3_f32, ACCENT),
        );
    } else if hovered {
        ui.painter().rect_stroke(
            rect,
            egui::Rounding::same(6.0),
            egui::Stroke::new(1.0_f32, BORDER_HI),
        );
    }
    out.inner
}

fn rs_text_area(ui: &mut egui::Ui, value: &mut String, rows: usize, mono: bool) -> egui::Response {
    let frame = egui::Frame::none()
        .fill(BG_FIELD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .rounding(egui::Rounding::same(6.0))
        .inner_margin(egui::Margin::same(9.0));
    let font = if mono { f_mono(12.0) } else { f_reg(12.8) };
    let out = frame.show(ui, |ui| {
        ui.set_width((ui.available_width() - 0.0).max(32.0));
        ui.add(
            egui::TextEdit::multiline(value)
                .frame(false)
                .desired_rows(rows)
                .desired_width(f32::INFINITY)
                .font(font)
                .text_color(TEXT_MAIN)
                .margin(egui::Margin::ZERO),
        )
    });
    let rect = out.response.rect;
    if out.inner.has_focus() {
        ui.painter().rect_stroke(
            rect,
            egui::Rounding::same(6.0),
            egui::Stroke::new(1.3_f32, ACCENT),
        );
    } else if out.response.hovered() {
        ui.painter().rect_stroke(
            rect,
            egui::Rounding::same(6.0),
            egui::Stroke::new(1.0_f32, BORDER_HI),
        );
    }
    out.inner
}

// ------------------------------------------------------------------ combo

fn rs_combo(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    options: &[(&str, &str)],
    width: f32,
) {
    let sel_text = options
        .iter()
        .find(|(v, _)| v.eq_ignore_ascii_case(value.trim()))
        .map(|(_, d)| (*d).to_string())
        .unwrap_or_else(|| value.clone());
    let combo_key = ui.make_persistent_id(("rscombo", id));
    let open_key = ui.make_persistent_id("rscombo_open");
    if !ui.is_enabled() {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 30.0), egui::Sense::hover());
        ui.painter().rect(
            rect,
            egui::Rounding::same(6.0),
            BG_FIELD,
            egui::Stroke::new(1.0_f32, BORDER),
        );
        ui.painter().text(
            egui::pos2(rect.left() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            sel_text,
            f_med(12.8),
            TEXT_DIM,
        );
        return;
    }
    let h = 30.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, h), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let was_open = ui.data(|d| d.get_temp::<egui::Id>(open_key) == Some(combo_key));
    let mut open = was_open;
    if resp.clicked() {
        open = !was_open;
        if open {
            ui.data_mut(|d| d.insert_temp(open_key, combo_key));
            sound::play(Sfx::Select);
        } else {
            ui.data_mut(|d| d.remove::<egui::Id>(open_key));
        }
    }
    let hover_key = combo_key.with("hov");
    let hover_t = ui.ctx().animate_bool_with_time(hover_key, resp.hovered() || open, 0.09);
    let fill = if open {
        BG_CARD_TOP
    } else {
        mix(BG_FIELD, BG_CARD, hover_t * 0.5)
    };
    let stroke = if open || resp.hovered() {
        mix(BORDER_HI, ACCENT, hover_t)
    } else {
        BORDER
    };
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect(rect, egui::Rounding::same(6.0), fill, egui::Stroke::new(1.0_f32, stroke));
        let clip = rect.shrink2(egui::vec2(8.0, 0.0)).intersect(ui.clip_rect());
        let galley = p.layout_no_wrap(sel_text, f_med(12.8), TEXT_MAIN);
        p.with_clip_rect(clip).galley(
            egui::pos2(
                rect.left() + 10.0,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            TEXT_MAIN,
        );
        // custom chevron
        let cx = rect.right() - 15.0;
        let cy = rect.center().y;
        let chev = if open || resp.hovered() { ACCENT } else { TEXT_MUTED };
        let s = egui::Stroke::new(1.7_f32, chev);
        if open {
            p.line_segment([egui::pos2(cx - 4.2, cy + 2.2), egui::pos2(cx, cy - 2.2)], s);
            p.line_segment([egui::pos2(cx, cy - 2.2), egui::pos2(cx + 4.2, cy + 2.2)], s);
        } else {
            p.line_segment([egui::pos2(cx - 4.2, cy - 2.2), egui::pos2(cx, cy + 2.2)], s);
            p.line_segment([egui::pos2(cx, cy + 2.2), egui::pos2(cx + 4.2, cy - 2.2)], s);
        }
    }
    if !open {
        return;
    }
    let pop_pos = rect.left_bottom() + egui::vec2(0.0, 4.0);
    let pop_width = width.max(rect.width()).max(240.0);
    let mut chosen: Option<usize> = None;
    let area_resp = egui::Area::new(combo_key.with("popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(pop_pos)
        .constrain(true)
        .show(ui.ctx(), |ui| {
            egui::Frame::none()
                .fill(BG_CARD)
                .stroke(egui::Stroke::new(1.0_f32, BORDER_HI))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::same(5.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 8.0),
                    blur: 22.0,
                    spread: 0.0,
                    color: egui::Color32::from_black_alpha(150),
                })
                .show(ui, |ui| {
                    ui.set_min_width(pop_width - 10.0);
                    ui.set_max_width((pop_width - 10.0).max(300.0));
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (i, (v, d)) in options.iter().enumerate() {
                        let selected = value.eq_ignore_ascii_case(v);
                        let row_w = ui.available_width();
                        let (r, r_resp) = ui.allocate_exact_size(
                            egui::vec2(row_w, 27.0),
                            egui::Sense::click(),
                        );
                        let hovered = r_resp.hovered();
                        if hovered {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let bg = if selected {
                            ACCENT_DIM
                        } else if hovered {
                            BG_CARD_TOP
                        } else {
                            egui::Color32::TRANSPARENT
                        };
                        let p = ui.painter();
                        if bg != egui::Color32::TRANSPARENT {
                            p.rect_filled(r, egui::Rounding::same(5.0), bg);
                        }
                        let fg = if selected {
                            ACCENT_HI
                        } else {
                            TEXT_MAIN
                        };
                        let g = p.layout_no_wrap((*d).to_string(), f_med(12.6), fg);
                        p.galley(
                            egui::pos2(r.left() + 10.0, r.center().y - g.size().y * 0.5),
                            g,
                            fg,
                        );
                        if r_resp.clicked() {
                            chosen = Some(i);
                        }
                    }
                });
        });
    if let Some(i) = chosen {
        *value = options[i].0.to_string();
        sound::play(Sfx::Select);
        ui.data_mut(|d| d.remove::<egui::Id>(open_key));
        ui.ctx().request_repaint();
        return;
    }
    let popup_rect = area_resp.response.rect;
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let clicked_anywhere = ui.input(|i| i.pointer.any_click());
    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
    let outside = clicked_anywhere
        && pointer
            .map(|p| !popup_rect.contains(p) && !rect.contains(p))
            .unwrap_or(true);
    if esc || outside {
        ui.data_mut(|d| d.remove::<egui::Id>(open_key));
        ui.ctx().request_repaint();
    }
}

// ------------------------------------------------------------------ slider

fn rs_slider(ui: &mut egui::Ui, value: &mut f32, range: std::ops::RangeInclusive<f32>, width: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 22.0), egui::Sense::click_and_drag());
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(f32::EPSILON);
    let mut changed = false;
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - (rect.left() + 7.0)) / (rect.width() - 14.0)).clamp(0.0, 1.0);
            let nv = min + t * span;
            if (nv - *value).abs() > f32::EPSILON {
                *value = nv;
                changed = true;
            }
        }
    }
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let track = egui::Rect::from_center_size(
        rect.center(),
        egui::vec2(rect.width() - 14.0, 4.0),
    );
    let p = ui.painter();
    p.rect_filled(track, egui::Rounding::same(2.0), BG_FIELD);
    let fill_w = track.width() * t;
    if fill_w > 0.5 {
        let fill = egui::Rect::from_min_size(track.left_top(), egui::vec2(fill_w, track.height()));
        p.rect_filled(fill, egui::Rounding::same(2.0), ACCENT);
    }
    let cx = track.left() + fill_w;
    let hovered = resp.hovered() || resp.dragged();
    p.circle_filled(egui::pos2(cx, rect.center().y), 6.5, BG_CARD);
    p.circle_stroke(
        egui::pos2(cx, rect.center().y),
        6.5,
        egui::Stroke::new(2.0_f32, if hovered { ACCENT_HI } else { ACCENT }),
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    changed
}

// ----------------------------------------------------------- progress/spinner

fn rs_spinner(ui: &mut egui::Ui, ctx: &egui::Context, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let t = ctx.input(|i| i.time);
    let p = ui.painter();
    let c = rect.center();
    p.circle_stroke(c, size * 0.36, egui::Stroke::new(2.0_f32, BORDER_HI));
    let a0 = (t * 4.0) as f32;
    let n = 10;
    for i in 0..n {
        let a = a0 + i as f32 * 0.17;
        let alpha_v = ((i as f32 / n as f32) * 255.0) as u8;
        let pos = c + egui::vec2(a.cos(), a.sin()) * (size * 0.36);
        p.circle_filled(pos, 1.6, alpha(ACCENT, alpha_v));
    }
    ctx.request_repaint_after(Duration::from_millis(33));
}

fn rs_separator(ui: &mut egui::Ui) {
    ui.add_space(3.0);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 1.0),
        egui::Sense::hover(),
    );
    ui.painter()
        .rect_filled(rect, egui::Rounding::ZERO, egui::Color32::from_rgb(27, 37, 52));
    ui.add_space(3.0);
}

