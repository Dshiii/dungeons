use crate::exit::Position;
use std::collections::{HashMap, VecDeque};
use std::io::{self, Write};
use crate::config::*;
use crate::player::*;
use crate::{exit, monster, wall};

pub(crate) const VIEW: [(Position, isize, isize); 21] = [
    (Position::N, 4, -2), (Position::N, 4, 2),
    (Position::N, 4, -1), (Position::N, 4, 1),
    (Position::N, 4, 0),
    (Position::O, 5, -1), (Position::O, 5, 1),
    (Position::O, 5, 0),
    (Position::A, 3, -2), (Position::B, 3, 2),
    (Position::C, 3, -1), (Position::D, 3, 1),
    (Position::E, 3, 0), (Position::F, 2, -1),
    (Position::G, 2, 1), (Position::H, 2, 0),
    (Position::I, 1, -1), (Position::J, 1, 1),
    (Position::K, 1, 0), (Position::L, 0, -1),
    (Position::M, 0, 1),
];

// ОТРИСОВКА
#[derive(Clone, Copy)]
struct Pixel { ch: char, color: Option<&'static str> }
impl Pixel { fn empty() -> Self { Self { ch: ' ', color: None } } }

struct Frame { pixels: [[Pixel; FRAME_WIDTH]; FRAME_HEIGHT] }

impl Frame {
    fn new() -> Self {
        let mut pixels = [[Pixel::empty(); FRAME_WIDTH]; FRAME_HEIGHT];
        for x in 1..FRAME_WIDTH - 1 {
            pixels[0][x] = Pixel { ch: '═', color: None };
            pixels[FRAME_HEIGHT - 1][x] = Pixel { ch: '═', color: None };
        }
        for y in 1..FRAME_HEIGHT - 1 {
            pixels[y][0] = Pixel { ch: '║', color: None };
            pixels[y][FRAME_WIDTH - 1] = Pixel { ch: '║', color: None };
        }
        pixels[0][0] = Pixel { ch: '╔', color: None };
        pixels[0][FRAME_WIDTH - 1] = Pixel { ch: '╗', color: None };
        pixels[FRAME_HEIGHT - 1][0] = Pixel { ch: '╚', color: None };
        pixels[FRAME_HEIGHT - 1][FRAME_WIDTH - 1] = Pixel { ch: '╝', color: None };
        Self { pixels }
    }
    fn overlay(&mut self, template: &str) {
        for (y, line) in template.lines().enumerate() {
            if y >= FRAME_HEIGHT { break; }
            for (x, symbol) in line.chars().enumerate() {
                if x >= FRAME_WIDTH { break; }
                if symbol != '`' { self.pixels[y][x] = Pixel { ch: symbol, color: None }; }
            }
        }
    }
    fn overlay_colored(&mut self, template: &str, color: &'static str) {
        for (y, line) in template.lines().enumerate() {
            if y >= FRAME_HEIGHT { break; }
            for (x, symbol) in line.chars().enumerate() {
                if x >= FRAME_WIDTH { break; }
                if symbol != '`' { self.pixels[y][x] = Pixel { ch: symbol, color: Some(color) }; }
            }
        }
    }
    fn draw_floor_text(&mut self, y: usize, text: &str) {
        if y >= FRAME_HEIGHT { return; }
        let chars: Vec<char> = text.chars().collect();
        let start = FRAME_WIDTH.saturating_sub(chars.len()) / 2;
        for (i, ch) in chars.into_iter().enumerate() {
            let x = start + i;
            if x > 0 && x < FRAME_WIDTH - 1 {
                self.pixels[y][x] = Pixel { ch, color: None };
            }
        }
    }
    fn draw_object(&mut self, lines: &[&str]) {
        let start = 9usize;
        for (i, line) in lines.iter().enumerate() {
            self.draw_floor_text(start + i, line);
        }
    }
    fn overlay_monster(&mut self, template: &str) {
        for (y, line) in template.lines().enumerate() {
            if y >= FRAME_HEIGHT { break; }
            for (x, symbol) in line.chars().enumerate() {
                if x >= FRAME_WIDTH { break; }
                if symbol != '`' {
                    self.pixels[y][x] = Pixel { ch: symbol, color: monster::monster_color(symbol) };
                }
            }
        }
    }
    fn to_strings(&self) -> Vec<String> {
        self.pixels.iter().map(|row| {
            let mut line = String::new();
            for px in row {
                if let Some(color) = px.color {
                    line.push_str(color);
                    line.push(px.ch);
                    line.push_str(RESET);
                } else { line.push(px.ch); }
            }
            line
        }).collect()
    }
}

fn render_view_to_frame(
    player: &Player,
    doors: &HashMap<(isize, isize), bool>,
    monster_pos: (isize, isize),
    exit_open: bool,
    safe_open: bool,
    key_found: bool,
    note_found: bool,
    map_found: bool,
) -> Frame {
    let mut frame = Frame::new();
    for (pos, forward, side) in VIEW {
        let (bx, by) = player.cell_at(forward, side);
        let cell = get_block(bx, by);
        match cell {
            Block::Wall => frame.overlay(wall::get_wall_template(pos)),
            Block::Door => {
                let open = *doors.get(&(bx, by)).unwrap_or(&false);
                if !open { frame.overlay(exit::get_door_template(pos)); }
            }
            Block::Exit => {
                let template = exit::get_door_template(pos);
                if exit_open { frame.overlay_colored(template, BRIGHT_GREEN); }
                else { frame.overlay_colored(template, RED); }
            }
            _ => {
                if side == 0 && forward == 1 {
                    match cell {
                        Block::Safe if safe_open && !key_found => frame.draw_object(&[
                            "  .------.", "  |  🗝  |", "  '------'", "    КЛЮЧ",
                        ]),
                        Block::Safe if safe_open && key_found => frame.draw_object(&[
                            "  .------.", "  |      |", "  '------'", "  ПУСТО",
                        ]),
                        Block::Safe => frame.draw_object(&[
                            "  .------.", "  |  []  |", "  |______|", "    СЕЙФ",
                        ]),
                        Block::Map if !map_found => frame.draw_object(&[
                            "  .------.", "  | MAP  |", "  |______|", "    КАРТА",
                        ]),
                        Block::Note if !note_found => frame.draw_object(&[
                            "  .------.", "  | NOTE |", "  |______|", "   БУМАЖКА",
                        ]),
                        _ => {}
                    }
                }
            }
        }
    }


    // Монстр появляется только после открытия сейфа
    if !safe_open { return frame; }

    let ((fx, fy), (rx, ry)) = player.vectors();
    let mdx = monster_pos.0 - player.x as isize;
    let mdy = monster_pos.1 - player.y as isize;
    let forward = mdx * fx + mdy * fy;
    let side = mdx * rx + mdy * ry;
    let dist = mdx.abs() + mdy.abs();
    if forward > 0 && forward <= 4 && dist <= 4 {
        if VIEW.iter().any(|(_, f, s)| *f == forward && *s == side) {
            let monster_cell = get_block(monster_pos.0, monster_pos.1);
            if monster_cell != Block::Wall {
                frame.overlay_monster(monster::get_monster_template_by_distance(dist as usize));
            }
        }
    }
    frame
}

// ПАНЕЛЬ, КАРТА И ИНФОРМАЦИЯ
fn clip_chars(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

const PANEL_INNER_WIDTH: usize = 42;

fn panel_line(value: &str) -> String {
    let mut visible = 0usize;
    let mut in_escape = false;
    for ch in value.chars() {
        if ch == '\x1b' { in_escape = true; continue; }
        if in_escape { if ch == 'm' { in_escape = false; } continue; }
        visible += 1;
    }
    let clipped = clip_chars(value, PANEL_INNER_WIDTH + 24);
    let padding = PANEL_INNER_WIDTH.saturating_sub(visible);
    format!("│ {}{} │", clipped, " ".repeat(padding))
}

fn panel_box(lines: &[String]) -> Vec<String> {
    let border = format!("┌{}┐", "─".repeat(PANEL_INNER_WIDTH + 2));
    let bottom = format!("└{}┘", "─".repeat(PANEL_INNER_WIDTH + 2));
    let mut out = vec![border];
    out.extend(lines.iter().map(|line| panel_line(line)));
    out.push(bottom);
    out
}

fn maze_distance(from: (isize, isize), to: (isize, isize), doors: &HashMap<(isize, isize), bool>) -> Option<usize> {
    if from == to { return Some(0); }
    let mut queue = VecDeque::new();
    let mut distances: HashMap<(isize, isize), usize> = HashMap::new();
    queue.push_back(from);
    distances.insert(from, 0);
    while let Some(pos) = queue.pop_front() {
        let next_distance = distances[&pos] + 1;
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let next = (pos.0 + dx, pos.1 + dy);
            if distances.contains_key(&next) { continue; }
            let block = get_block(next.0, next.1);
            if block == Block::Wall || (block == Block::Door && !*doors.get(&next).unwrap_or(&false)) { continue; }
            if next == to { return Some(next_distance); }
            distances.insert(next, next_distance);
            queue.push_back(next);
        }
    }
    None
}

fn minimap_lines(
    player: &Player,
    doors: &HashMap<(isize, isize), bool>,
    monster_pos: (isize, isize),
    safe_open: bool,
    exit_open: bool,
    key_found: bool,
    note_found: bool,
    map_found: bool,
) -> Vec<String> {
    // чтоб было аккуратно и ровно
    
    let inner_width = PANEL_INNER_WIDTH + 2;
    let left = (inner_width - MAP_WIDTH) / 2;
    let right = inner_width - MAP_WIDTH - left;
    let mut lines = vec![format!("┌{}┐", "─".repeat(inner_width))];
    let title = "КАРТА ПОДЗЕМЕЛЬЯ";
    let title_pad = (inner_width - title.chars().count()) / 2;
    lines.push(format!("│{}{}{}│", " ".repeat(title_pad), title,
        " ".repeat(inner_width - title_pad - title.chars().count())));
    for y in (0..MAP_HEIGHT).rev() {
        let mut row = String::from(" ".repeat(left));
        for x in 0..MAP_WIDTH {
            let pos = (x as isize, y as isize);
            let symbol = if pos == (player.x as isize, player.y as isize) {
                '@'
            } else if safe_open && pos == monster_pos {
                'M'
            } else {
                match get_block(pos.0, pos.1) {
                    Block::Wall => '#',
                    Block::Floor => '.',
                    Block::Door => if *doors.get(&pos).unwrap_or(&false) { '/' } else { '+' },
                    Block::Exit => 'E',
                    Block::Safe => if safe_open && key_found { '.' } else { 'S' },
                    Block::Map => if map_found { '.' } else { 'm' },
                    Block::Note => if note_found { '.' } else { '?' },
                }
            };
            let color = if pos == (player.x as isize, player.y as isize) {
                Some(BLUE)
            } else if safe_open && pos == monster_pos {
                Some(PURPLE)
            } else {
                match get_block(pos.0, pos.1) {
                    Block::Door => Some(if *doors.get(&pos).unwrap_or(&false) { BRIGHT_GREEN } else { RED }),
                    Block::Exit => Some(if exit_open { BRIGHT_GREEN } else { RED }),
                    _ => None,
                }
            };
            if let Some(color) = color { row.push_str(color); row.push(symbol); row.push_str(RESET); }
            else { row.push(symbol); }
        }
        row.push_str(&" ".repeat(right));
        lines.push(format!("│{}│", row));
    }
    lines.push(format!("└{}┘", "─".repeat(inner_width)));
    lines
}

fn side_panel_box(lines: &[String]) -> Vec<String> {
    let width = PANEL_INNER_WIDTH + 2;
    let mut out = vec![format!("┌{}┐", "─".repeat(width))];
    for line in lines {
        out.push(format!("│{}{}│", line, " ".repeat(width.saturating_sub(line.chars().count()))));
    }
    out.push(format!("└{}┘", "─".repeat(width)));
    out
}

fn centered_line(text: &str) -> String {
    let width = PANEL_INNER_WIDTH + 2;
    let len = text.chars().count();
    let left = width.saturating_sub(len) / 2;
    format!("{}{}{}", " ".repeat(left), text, " ".repeat(width.saturating_sub(left + len)))
}

pub(crate) fn show(
    player: &Player,
    doors: &HashMap<(isize, isize), bool>,
    monster_pos: (isize, isize),
    safe_open: bool,
    key_found: bool,
    key_selected: bool,
    exit_open: bool,
    note_found: bool,
    map_found: bool,
    map_visible: bool,
    inventory_open: bool,
    side_view: u8,
) {
    print!("\x1b[2J\x1b[1;1H");
    let frame = render_view_to_frame(player, doors, monster_pos, exit_open, safe_open, key_found, note_found, map_found);
    let mut game = frame.to_strings();
    let mut controls = vec![
        "УПРАВЛЕНИЕ".to_string(),
        format!("ПОЗИЦИЯ: X={}, Y={}", player.x, player.y),
        format!("НАПРАВЛЕНИЕ: {}", player.direction_name()),
        String::new(),
        "W / S — ВПЕРЁД / НАЗАД".to_string(),
        "A / D — ПОВОРОТ НАЛЕВО / НАПРАВО".to_string(),
        "E — ДЕЙСТВИЕ".to_string(),
        "T — ИНВЕНТАРЬ".to_string(),
        "Q — ВЫЙТИ ИЗ ИГРЫ".to_string(),
        String::new(),
        "ЦЕЛЬ".to_string(),
        if note_found { format!("{}✓ БУМАЖКА{}", BRIGHT_GREEN, RESET) } else { "□ БУМАЖКА".to_string() },
        if map_found { format!("{}✓ КАРТА{}", BRIGHT_GREEN, RESET) } else { "□ КАРТА".to_string() },
        if key_found { format!("{}✓ КЛЮЧ{}", BRIGHT_GREEN, RESET) } else { "□ КЛЮЧ".to_string() },
        if exit_open { format!("{}✓ ВЫХОД{}", BRIGHT_GREEN, RESET) } else { "□ ВЫХОД".to_string() },
    ];
    if safe_open {
        let distance = maze_distance((player.x as isize, player.y as isize), monster_pos, doors).unwrap_or(0);
        controls.push(format!("ДО МОНСТРА: {} ШАГОВ", distance));
        controls.push(if distance <= 3 { "МОНСТР СОВСЕМ РЯДОМ!".to_string() }
                      else { "МОНСТР ПРИБЛИЖАЕТСЯ".to_string() });
    } else {
        controls.push("МОНСТР ПОЯВИТСЯ ПОСЛЕ".to_string());
        controls.push("ОТКРЫТИЯ СЕЙФА".to_string());
    }
    let mut control_panel = panel_box(&controls);

    let side_lines = if inventory_open {
        vec![
            centered_line("ИНВЕНТАРЬ"), String::new(),
            centered_line(if map_found { "1 — ОТКРЫТЬ КАРТУ" } else { "1 — КАРТА (НЕТ)" }),
            centered_line(if key_selected { "2 — ВЫБРАТЬ КЛЮЧ" } else if key_found { "2 — ВЗЯТЬ КЛЮЧ" } else { "2 — КЛЮЧ (НЕТ)" }),
            centered_line(if note_found { "3 — ПРОЧИТАТЬ БУМАЖКУ" } else { "3 — БУМАЖКА (НЕТ)" }),
            String::new(), centered_line("T — ЗАКРЫТЬ"),
        ]
    } else if side_view == 2 && note_found {
        vec![centered_line("БУМАЖКА"), String::new(), centered_line("КОД СЕЙФА:"),
             centered_line(SAFE_CODE), String::new(),
             centered_line(&format!("КАРТА: X={}, Y={}", MAP_ITEM_POS.0, MAP_ITEM_POS.1))]
    } else if side_view == 3 && key_found {
        vec![centered_line("КЛЮЧ"), String::new(), centered_line("[ КЛЮЧ ]"),
             centered_line("ГОТОВ К ВЫХОДУ")]
    } else if side_view == 1 && map_found && map_visible {
        minimap_lines(player, doors, monster_pos, safe_open, exit_open, key_found, note_found, map_found)
    } else {
        vec![centered_line("НАЖМИ T — ИНВЕНТАРЬ")]
    };

    let mut side_panel = if side_lines.first().map(|s| s.starts_with('┌')).unwrap_or(false) {
        side_lines
    } else { side_panel_box(&side_lines) };
    let height = game.len().max(control_panel.len()).max(side_panel.len());
    while game.len() < height { game.push(" ".repeat(FRAME_WIDTH)); }
    while control_panel.len() < height { control_panel.push(String::new()); }
    while side_panel.len() < height { side_panel.push(format!("│{}│", " ".repeat(PANEL_INNER_WIDTH + 2))); }
    for i in 0..height {
        println!("{:<game_width$}   {:<side_width$}   {}",
            game[i], side_panel[i], control_panel[i],
            game_width = FRAME_WIDTH, side_width = PANEL_INNER_WIDTH + 2);
    }
    let _ = io::stdout().flush();
}


