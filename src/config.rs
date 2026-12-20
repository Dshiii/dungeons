use std::sync::OnceLock;
use std::collections::HashMap;

// НАСТРОЙКИ И КООРДИНАТЫ КАРТЫ
pub(crate) const MAP_WIDTH: usize = 35;
pub(crate) const MAP_HEIGHT: usize = 21;
pub(crate) const FRAME_WIDTH: usize = 26;
pub(crate) const FRAME_HEIGHT: usize = 14;

pub(crate) const RED: &str = "\x1b[31m";
pub(crate) const BRIGHT_GREEN: &str = "\x1b[92m";
pub(crate) const BLUE: &str = "\x1b[94m";
pub(crate) const PURPLE: &str = "\x1b[95m";
pub(crate) const RESET: &str = "\x1b[0m";

pub(crate) const PLAYER_START: (isize, isize) = (1, 1);
pub(crate) const MONSTER_START: (isize, isize) = (33, 1);
pub(crate) const SAFE_POS: (isize, isize) = (7, 7);
pub(crate) const MAP_ITEM_POS: (isize, isize) = (17, 11);
pub(crate) const NOTE_POS: (isize, isize) = (3, 1);
pub(crate) const EXIT_POS: (isize, isize) = (33, 19);
pub(crate) const SAFE_CODE: &str = "4173";
pub(crate) const DOOR_POSITIONS: [(isize, isize); 20] = [
    (12, 5), (22, 11), (16, 17), (28, 7),
    (6, 3), (18, 5), (26, 13), (8, 15),
    (30, 17), (4, 9), (20, 19), (14, 9),
    (10, 3), (24, 3), (2, 7), (32, 9),
    (12, 13), (22, 15), (4, 17), (18, 3),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Block {
    Wall,
    Floor,
    Door,
    Exit,
    Safe,
    Map,
    Note,
}

// ЛАБИРИНТ
static MAZE: OnceLock<[[Block; MAP_WIDTH]; MAP_HEIGHT]> = OnceLock::new();

// Создаёт лабиринт с коридорами и несколькими просторными комнатами
pub(crate) fn maze() -> &'static [[Block; MAP_WIDTH]; MAP_HEIGHT] {
    MAZE.get_or_init(|| {
        let mut m = [[Block::Wall; MAP_WIDTH]; MAP_HEIGHT];
        let mut stack = vec![(1isize, 1isize)];
        let mut seed: u32 = 0x5EED_2026;
        m[1][1] = Block::Floor;

        while let Some(&(x, y)) = stack.last() {
            let mut options = Vec::new();
            for (dx, dy) in [(0isize, 2isize), (2, 0), (0, -2), (-2, 0)] {
                let nx = x + dx;
                let ny = y + dy;
                if nx > 0 && ny > 0
                    && nx < MAP_WIDTH as isize - 1
                    && ny < MAP_HEIGHT as isize - 1
                    && m[ny as usize][nx as usize] == Block::Wall
                {
                    options.push((nx, ny, dx, dy));
                }
            }

            if options.is_empty() {
                stack.pop();
            } else {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let (nx, ny, dx, dy) = options[(seed as usize) % options.len()];
                m[(y + dy / 2) as usize][(x + dx / 2) as usize] = Block::Floor;
                m[ny as usize][nx as usize] = Block::Floor;
                stack.push((nx, ny));
            }
        }

        for y in 1..MAP_HEIGHT - 1 {
            for x in 1..MAP_WIDTH - 1 {
                let horizontal_loop = x % 2 == 0 && y % 2 == 1
                    && m[y][x] == Block::Wall
                    && m[y][x - 1] == Block::Floor && m[y][x + 1] == Block::Floor;
                let vertical_loop = y % 2 == 0 && x % 2 == 1
                    && m[y][x] == Block::Wall
                    && m[y - 1][x] == Block::Floor && m[y + 1][x] == Block::Floor;
                if horizontal_loop || vertical_loop {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    if seed % 100 < 6 { m[y][x] = Block::Floor; }
                }
            }
        }

        for (cx, cy) in [SAFE_POS, MAP_ITEM_POS] {
            for y in cy - 2..=cy + 2 {
                for x in cx - 2..=cx + 2 {
                    if x > 0 && y > 0
                        && x < MAP_WIDTH as isize - 1
                        && y < MAP_HEIGHT as isize - 1
                    {
                        m[y as usize][x as usize] = Block::Floor;
                    }
                }
            }
        }

        m[5][10] = Block::Wall;

        for (x, y) in DOOR_POSITIONS {
            m[y as usize][(x - 1) as usize] = Block::Floor;
            m[y as usize][x as usize] = Block::Door;
            m[y as usize][(x + 1) as usize] = Block::Floor;
        }

        m[PLAYER_START.1 as usize][PLAYER_START.0 as usize] = Block::Floor;
        m[1][2] = Block::Floor;
        m[NOTE_POS.1 as usize][NOTE_POS.0 as usize] = Block::Floor;
        m[MONSTER_START.1 as usize][MONSTER_START.0 as usize] = Block::Floor;
        m[SAFE_POS.1 as usize][SAFE_POS.0 as usize] = Block::Safe;
        m[MAP_ITEM_POS.1 as usize][MAP_ITEM_POS.0 as usize] = Block::Map;
        m[NOTE_POS.1 as usize][NOTE_POS.0 as usize] = Block::Note;
        m[EXIT_POS.1 as usize][EXIT_POS.0 as usize] = Block::Exit;
        m
    })
}


pub(crate) fn get_block(x: isize, y: isize) -> Block {
    if x < 0 || y < 0 || x >= MAP_WIDTH as isize || y >= MAP_HEIGHT as isize {
        return Block::Wall;
    }
    maze()[y as usize][x as usize]
}

pub(crate) fn player_can_enter(
    block: Block,
    pos: (isize, isize),
    doors: &HashMap<(isize, isize), bool>,
    exit_open: bool,
) -> bool {
    match block {
        Block::Wall => false,
        Block::Door => *doors.get(&pos).unwrap_or(&false),
        Block::Exit => exit_open,
        _ => true,
    }
}

