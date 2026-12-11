//! Settings tab: the options that are for every host, kept in `config.toml`.

use super::*;
use ratatui::widgets::Wrap;

/// The keep-alive values that the page steps through, in seconds. `0` is off. Any other value in
/// `config.toml` still works, and the next step goes to the next value in the list.
const KEEP_ALIVE_STEPS: [u32; 6] = [0, 15, 30, 60, 120, 300];
/// The same for the time a session must last before a broken connection is asked about. `0` is never.
const RECONNECT_STEPS: [u32; 6] = [0, 10, 30, 60, 120, 300];

const ROWS: usize = 3;
const WHEEL: usize = 0;
const KEEP_ALIVE: usize = 1;
const RECONNECT: usize = 2;

/// The value after `now` in `steps`, or the one before it. The ends wrap round.
fn step(steps: &[u32], now: u32, forward: bool) -> u32 {
    if forward {
        steps.iter().copied().find(|s| *s > now).unwrap_or(steps[0])
    } else {
        steps.iter().rev().copied().find(|s| *s < now).unwrap_or(steps[steps.len() - 1])
    }
}

impl App {
    /// What each row shows: its name, its value, whether the value is on, and what it does.
    fn setting_rows(&self) -> [(&'static str, String, bool, &'static str); ROWS] {
        let keep = self.cfg.keep_alive;
        let re = self.cfg.reconnect_after;
        [
            (
                "Invert the mouse wheel",
                if self.cfg.invert_scroll { "on" } else { "off" }.to_string(),
                self.cfg.invert_scroll,
                "Turn it on when the wheel or the trackpad scrolls the wrong way.",
            ),
            (
                "Keep-alive",
                if keep == 0 { "off".to_string() } else { format!("{keep} s") },
                keep != 0,
                "Seconds between the messages that keep an idle session open. A host's own keep-alive wins, and so does a ServerAliveInterval in ~/.ssh/config.",
            ),
            (
                "Ask to reconnect after",
                if re == 0 { "never".to_string() } else { format!("{re} s") },
                re != 0,
                "When a session ends with the ssh exit code 255 after at least this many seconds, sx asks to connect again. A shorter session means that ssh could not connect. A session with a remote command is never asked.",
            ),
        ]
    }

    /// Changes the selected setting. `forward` steps a value on, and the other way steps it back.
    fn change_setting(&mut self, forward: bool) {
        match self.set_state.selected() {
            Some(WHEEL) => self.cfg.invert_scroll = !self.cfg.invert_scroll,
            Some(KEEP_ALIVE) => self.cfg.keep_alive = step(&KEEP_ALIVE_STEPS, self.cfg.keep_alive, forward),
            Some(RECONNECT) => self.cfg.reconnect_after = step(&RECONNECT_STEPS, self.cfg.reconnect_after, forward),
            _ => return,
        }
        self.save_cfg();
    }

    pub(super) fn on_key_settings(&mut self, k: KeyEvent) {
        if self.global_nav(k) {
            return;
        }
        match k.code {
            KeyCode::Up => Self::move_sel(&mut self.set_state, ROWS, -1),
            KeyCode::Down => Self::move_sel(&mut self.set_state, ROWS, 1),
            KeyCode::Left => self.change_setting(false),
            KeyCode::Right | KeyCode::Char(' ') | KeyCode::Enter => self.change_setting(true),
            KeyCode::Esc => self.quit = true,
            _ => {}
        }
    }

    pub(super) fn mouse_settings(&mut self, x: u16, y: u16, wheel: Option<isize>, click: bool) {
        if let Some(d) = wheel {
            return Self::move_sel(&mut self.set_state, ROWS, d);
        }
        let list = self.hits.set_list;
        if click && inside(list, x, y) {
            let i = (y - list.y) as usize;
            if i < ROWS {
                self.set_state.select(Some(i));
                if self.is_double_click(Tab::Settings, i) {
                    self.change_setting(true);
                }
            }
        }
    }

    pub(super) fn draw_settings(&mut self, f: &mut Frame, area: Rect) {
        let dim = Style::new().add_modifier(Modifier::DIM);
        let block = Block::bordered().title(" Settings for all hosts ");
        let inner = block.inner(area);
        f.render_widget(block, area);
        let [list_a, help_a] = Layout::vertical([Constraint::Length(ROWS as u16), Constraint::Min(0)]).areas(inner);
        self.hits.set_list = list_a;
        let rows = self.setting_rows();
        let items: Vec<ListItem> = rows
            .iter()
            .map(|(name, value, on, _)| {
                let color = if *on { Style::new().fg(Color::Green) } else { dim };
                ListItem::new(Line::from(vec![Span::raw(format!(" {name:<26}")), Span::styled(value.clone(), color)]))
            })
            .collect();
        let list = List::new(items).highlight_style(Style::new().add_modifier(Modifier::REVERSED));
        f.render_stateful_widget(list, list_a, &mut self.set_state);
        if let Some(i) = self.set_state.selected() {
            let text = vec![Line::raw(""), Line::styled(format!(" {}", rows[i].3), dim)];
            f.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), help_a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn keep_alive_steps_wrap_round_and_pass_a_value_from_the_file() {
        let s = &super::KEEP_ALIVE_STEPS;
        assert_eq!(step(s, 0, true), 15);
        assert_eq!(step(s, 300, true), 0);
        assert_eq!(step(s, 0, false), 300);
        assert_eq!(step(s, 45, true), 60);
        assert_eq!(step(s, 45, false), 30);
    }
}
