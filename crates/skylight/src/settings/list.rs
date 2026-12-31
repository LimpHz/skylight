//! A list to choose one thing from. It opens below its button, over the rest of
//! the page and all that moves on it.

use super::*;
use std::cell::RefCell;

/// How high one line of it is.
const OPTION: f32 = 32.0;
pub(super) const VISIBLE_FONT_ROWS: usize = 12;

/// The list that is open: its options, the chosen one, what it sets, where it is
/// and which option is pointed at.
pub(super) struct OpenList<'a> {
    pub options: &'a [Cow<'static, str>],
    pub at: Option<usize>,
    pub what: Which,
    pub area: Area,
    pub first: usize,
    pub over: Option<usize>,
    /// The middle of its button.
    pub from: f32,
}

/// The button of a list, in the middle of its row, and the open list.
pub(super) fn list_areas(options: &[impl AsRef<str>], r: &Range<f32>) -> (Area, Area) {
    let w = options.iter().map(|o| units(o.as_ref()) * 7.3).fold(0.0, f32::max) + 60.0;
    let button = (X + W - INSET - w, (r.start + r.end) / 2.0 - 15.0, w, 30.0);
    (button, (button.0, button.1 + button.3 + 5.0, w, OPTION * options.len() as f32 + 10.0))
}

impl Settings {
    pub(super) fn open_list(&self) -> Option<OpenList<'_>> {
        let (_, item, r) = self.placed().nth(self.unfolded?)?;
        let Item::List { options, at, what, .. } = item else { return None };
        let (button, mut area) = list_areas(options, &r);
        let visible = if *what == Which::Font { options.len().min(VISIBLE_FONT_ROWS) } else { options.len() };
        let first = if *what == Which::Font {
            self.list_offset.min(options.len().saturating_sub(visible))
        } else {
            0
        };
        area.3 = OPTION * visible as f32 + 10.0;
        // A long one moves up, so that its end stays in the window.
        area.1 = area.1.min(self.scroll + SIZE.1 - area.3 - 12.0).max(self.scroll + PAGE.1 + 4.0);
        let line = |n: usize| (area.0, area.1 + 5.0 + (n - first) as f32 * OPTION, area.2, OPTION);
        let over = self.spot().and_then(|at| (first..first + visible).find(|n| inside(line(*n), at)));
        Some(OpenList { options, at: *at, what: *what, area, first, over, from: button.1 + button.3 / 2.0 })
    }

    /// Draws the open list, or clears what is left of it.
    pub(super) fn paint_list(&mut self, ui: &Ui) -> Result<()> {
        let area = self.open_list().map(|l| (l.area, l.from));
        let was = std::mem::replace(&mut self.folded, area.is_some());
        let Some(((x, y, w, h), from)) = area else {
            // It leaves as it was, and is let go with the page.
            return if was { self.unroll(ui, false) } else { Ok(()) };
        };
        // With room for its shadow.
        let (x, y, w, h) = (x - 4.0, y - 2.0, w + 8.0, h + 10.0);
        self.fold.visual.SetOffset(ui.v3((x, y)))?;
        self.fold.resize(ui, (w, h))?;
        self.fold.redraw_from(ui, (x, y), |c| {
            self.open_list().map_or(Ok(()), |list| draw_list(c, &list, &self.font_samples, self.font_scale))
        })?;
        // Out of its button, which a long one lies over.
        self.fold.visual.SetCenterPoint(ui.v3((w / 2.0, (from - y).clamp(0.0, h))))?;
        if was { Ok(()) } else { self.unroll(ui, true) }
    }

    /// The list comes out of its button, or goes back.
    fn unroll(&self, ui: &Ui, open: bool) -> Result<()> {
        let list: Visual = self.fold.visual.cast()?;
        let to = |what: &str, from: f32, to: f32, time: u64| {
            let time = if ui.motion { time } else { 1 };
            // Without a start it goes on from where it is.
            if open { run1(ui, &list, what, &[(0.0, from), (1.0, to)], time) } else { run1(ui, &list, what, &[(1.0, from)], time) }
        };
        to("Opacity", 0.0, 1.0, if open { 130 } else { 110 })?;
        to("Scale.X", 0.97, 1.0, 200)?;
        to("Scale.Y", 0.86, 1.0, 200)
    }

    /// Nothing is kept of a list that is closed.
    pub(super) fn forget_list(&mut self, ui: &Ui) -> Result<()> {
        if self.folded {
            return Ok(());
        }
        self.fold.resize(ui, (1.0, 1.0))?;
        self.fold.redraw(ui, |_| Ok(()))
    }
}

fn draw_list(c: &Canvas, list: &OpenList, font_samples: &RefCell<HashMap<Option<String>, Text>>, font_scale: f32) -> Result<()> {
    let area = list.area;
    c.card((area.0 - 2.0, area.1 + 3.0, area.2 + 4.0, area.3 + 3.0), 15.0, &c.color((0.0, 0.0, 0.0), 0.35)?);
    c.card(area, 14.0, &c.color((0.17, 0.17, 0.185), 1.0)?);
    c.frame(area, 14.0, 1.0, &c.white(0.16)?);
    let end = if list.what == Which::Font {
        (list.first + VISIBLE_FONT_ROWS).min(list.options.len())
    } else {
        list.options.len()
    };
    if list.what == Which::Font {
        let nearby = list.first.saturating_sub(VISIBLE_FONT_ROWS)..(end + VISIBLE_FONT_ROWS).min(list.options.len());
        let visible: Vec<_> = nearby
            .filter_map(|n| crate::app::font_families().get(n).map(|(_, family)| family.clone()))
            .collect();
        font_samples.borrow_mut().retain(|family, _| visible.contains(family));
    }
    for n in list.first..end {
        let text = &list.options[n];
        let row = n - list.first;
        let line = (area.0 + 5.0, area.1 + 5.0 + row as f32 * OPTION, area.2 - 10.0, OPTION);
        if list.over == Some(n) {
            c.card(line, 10.0, &c.color(BLUE, 1.0)?);
        }
        let text_area = (line.0 + 9.0, line.1, line.2 - 34.0, line.3);
        let ink = c.white(1.0)?;
        if list.what == Which::Font {
            let family = crate::app::font_families().get(n).and_then(|(_, family)| family.as_deref());
            let key = family.map(str::to_owned);
            let mut samples = font_samples.borrow_mut();
            if !samples.contains_key(&key) {
                let mut sample = Text::new(family)?;
                sample.set_size_scale(font_scale);
                samples.insert(key.clone(), sample);
            }
            samples.get(&key).expect("font preview is cached").draw(c.dc, text, style(13.0, 560.0, Align::Left), text_area, &ink)?;
        } else {
            c.text.draw(c.dc, text, style(13.0, 560.0, Align::Left), text_area, &ink)?;
        }
        if list.at == Some(n) {
            icon(c, &icons::CHECK, (line.0 + line.2 - 14.0, line.1 + line.3 / 2.0), 14.0, 1.0)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_opens_below_its_button_and_stays_on_the_page() {
        for options in [vec!["Khmer (ខ្មែរ)", "English", "Chinese (简体中文)", "Turkish (Türkçe)"], vec!["简体中文", "English"]] {
            let (button, open) = list_areas(&options, &(HEAD_Y..HEAD_Y + 46.0));
            assert!(button.0 >= X + 200.0 && button.0 + button.2 <= X + W - INSET);
            assert!(open.1 >= button.1 + button.3 && (open.0, open.2) == (button.0, button.2));
            assert!(open.3 >= OPTION * options.len() as f32);
        }
    }
}
