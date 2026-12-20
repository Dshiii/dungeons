use std::collections::{HashMap, VecDeque};
use crate::config::*;
use crate::player::Player;

// МОНСТР ИЩЕТ КОРОТКИЙ ПУТЬ К ИГРОКУ (он не может проходить через закрытые дверки)
fn monster_walkable(x: isize, y: isize, doors: &HashMap<(isize, isize), bool>) -> bool {
    match get_block(x, y) {
        Block::Wall => false,
        Block::Door => *doors.get(&(x, y)).unwrap_or(&false),
        _ => true,
    }
}

fn bfs_next_step(from: (isize, isize), to: (isize, isize), doors: &HashMap<(isize, isize), bool>) -> Option<(isize, isize)> {
    if from == to { return None; }
    let mut queue = VecDeque::from([from]);
    let mut previous = HashMap::from([(from, from)]);
    while let Some(current) = queue.pop_front() {
        if current == to {
            let mut step = current;
            while previous[&step] != from && step != from { step = previous[&step]; }
            return Some(step);
        }
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let next = (current.0 + dx, current.1 + dy);
            if !previous.contains_key(&next) && monster_walkable(next.0, next.1, doors) {
                previous.insert(next, current);
                queue.push_back(next);
            }
        }
    }
    None
}

pub(crate) fn move_monster(
    monster_pos: (isize, isize),
    player: &Player,
    doors: &HashMap<(isize, isize), bool>,
) -> (isize, isize) {
    let target = (player.x as isize, player.y as isize);
    let Some(next) = bfs_next_step(monster_pos, target, doors) else { return monster_pos; };
    next
}

