use std::collections::HashMap;
use std::io::{self, Write};
use crate::config::*;
use crate::player::*;
use crate::render::show;
use crate::monster2::move_monster;

// УПРАВЛЕНИЕ И ГЛАВНЫЙ ИГРОВОЙ ЦИКЛ
fn try_move_player(player: &mut Player, forward: isize, doors: &HashMap<(isize, isize), bool>, exit_open: bool) {
    let (nx, ny) = player.cell_at(forward, 0);
    let block = get_block(nx, ny);
    if !player_can_enter(block, (nx, ny), doors, exit_open) {
        match block {
            Block::Wall => println!("СТЕНА. ПУТИ НЕТ."),
            Block::Door => println!("ДВЕРЬ ЗАКРЫТА. НАЖМИ E, ЧТОБЫ ОТКРЫТЬ."),
            Block::Exit => println!("ВЫХОД ЗАПЕРТ. НАЙДИ КЛЮЧ В СЕЙФЕ."),
            _ => println!("ПРОЙТИ НЕЛЬЗЯ."),
        }
        return;
    }
    player.x = nx as usize;
    player.y = ny as usize;
}

pub(crate) fn run() {
    let mut player = Player::new(PLAYER_START.0 as usize, PLAYER_START.1 as usize);
    let mut doors: HashMap<(isize, isize), bool> = HashMap::new();
    let mut monster_pos = MONSTER_START;
    let mut safe_open = false;
    let mut key_found = false;
    let mut key_selected = false;
    let mut exit_open = false;
    let mut note_read = false;
    let mut map_found = false;
    let mut map_visible = true;
    let mut inventory_open = false;
    let mut side_view = 0u8;

    println!("ПОДЗЕМЕЛЬЕ: НЕ ОГЛЯДЫВАЙСЯ");
    println!("Найди карту, открой сейф, возьми ключ и доберись до выхода.");
    println!("Монстр появится только после открытия сейфа.");
    println!("W/S — шаг, A/D — поворот, E — действие, T — инвентарь, Q — выход.");
    show(&player, &doors, monster_pos, safe_open, key_found, key_selected, exit_open, note_read, map_found, map_visible, inventory_open, side_view);

    loop {
        print!("\nТВОЙ ХОД > ");
        let _ = io::stdout().flush();
        let mut command = String::new();
        if io::stdin().read_line(&mut command).unwrap_or(0) == 0 { break; }
        let upper = command.trim().to_ascii_uppercase();
        if upper == "Q" { println!("Ты покинул подземелье."); break; }
        let mut valid_turn = true;

        match upper.as_str() {
            "W" => try_move_player(&mut player, 1, &doors, exit_open),
            "S" => try_move_player(&mut player, -1, &doors, exit_open),
            "A" => player.turn_left(),
            "D" => player.turn_right(),
            "T" => { inventory_open = !inventory_open; side_view = 0; }
            "1" if inventory_open => {
                if map_found { side_view = 1; map_visible = true; inventory_open = false; }
                else { println!("КАРТА ЕЩЁ НЕ НАЙДЕНА."); }
            }
            "2" if inventory_open => {
                if key_found { key_selected = true; side_view = 3; inventory_open = false; }
                else { println!("КЛЮЧ ЕЩЁ НЕ НАЙДЕН."); }
            }
            "3" if inventory_open => {
                if note_read { side_view = 2; inventory_open = false; }
                else { println!("БУМАЖКА ЕЩЁ НЕ НАЙДЕНА."); }
            }
            "E" => {
                let front = player.cell_at(1, 0);
                match get_block(front.0, front.1) {
                    Block::Door => {
                        let open = *doors.get(&front).unwrap_or(&false);
                        doors.insert(front, !open);
                        if open { println!("ТЫ ЗАКРЫЛ ДВЕРЬ."); }
                        else { println!("ТЫ ОТКРЫЛ ДВЕРЬ."); }
                    }
                    Block::Note => {
                        note_read = true;
                        side_view = 2;
                        println!("БУМАЖКА ДОБАВЛЕНА В ИНВЕНТАРЬ. НАЖМИ T, ЗАТЕМ 3, ЧТОБЫ ПРОЧИТАТЬ.");
                    }
                    Block::Map => {
                        if !map_found {
                            map_found = true;
                            side_view = 1;
                            map_visible = true;
                            println!("КАРТА ПОДОБРАНА! ОНА ДОБАВЛЕНА В ИНВЕНТАРЬ.");
                        } else {
                            println!("КАРТА УЖЕ В ИНВЕНТАРЕ.");
                        }
                    }
                    Block::Safe => {
                        if safe_open && !key_found {
                            key_found = true;
                            println!("ТЫ ПОДОБРАЛ КЛЮЧ ИЗ ОТКРЫТОГО СЕЙФА!");
                        } else if safe_open {
                            println!("СЕЙФ ПУСТ. КЛЮЧ УЖЕ В ИНВЕНТАРЕ.");
                        } else if note_read {
                            print!("ВПИШИТЕ КОД: ");
                            let _ = io::stdout().flush();
                            let mut entered_code = String::new();
                            if io::stdin().read_line(&mut entered_code).is_ok()
                                && entered_code.trim() == SAFE_CODE
                            {
                                safe_open = true;
                                println!("СЕЙФ ОТКРЫТ! ВНУТРИ ЛЕЖИТ КЛЮЧ. НАЖМИ E, ЧТОБЫ ЕГО ВЗЯТЬ.");
                                println!("ГРОМКИЙ МЕТАЛЛИЧЕСКИЙ ЗВУК РАЗНОСИТСЯ ПО ПОДЗЕМЕЛЬЮ...");
                            } else {
                                println!("НЕВЕРНЫЙ КОД. ПОПРОБУЙ СНОВА.");
                            }
                        } else {
                            println!("СНАЧАЛА ПРОЧИТАЙ БУМАЖКУ У СТАРТА.");
                        }
                    }
                    Block::Exit => {
                        if key_found && key_selected {
                            exit_open = true;
                            println!("КЛЮЧ ПОВЕРНУЛСЯ. ВЫХОД ОТКРЫТ! БЕГИ!");
                        } else {
                            println!("СНАЧАЛА ВЫБЕРИ КЛЮЧ В ИНВЕНТАРЕ: T → 2.");
                        }
                    }
                    _ => println!("ПЕРЕД ТОБОЙ НЕТ НИЧЕГО, С ЧЕМ МОЖНО ВЗАИМОДЕЙСТВОВАТЬ."),
                }
            }
            _ => { println!("НЕИЗВЕСТНАЯ КОМАНДА."); valid_turn = false; }
        }

        if !valid_turn { continue; }
        // игра заканчивается
        if (player.x as isize, player.y as isize) == EXIT_POS && exit_open {
            show(&player, &doors, monster_pos, safe_open, key_found, key_selected, exit_open, note_read, map_found, map_visible, inventory_open, side_view);
            println!("\nТЫ ОТКРЫЛ ДВЕРЬ И СБЕЖАЛ ИЗ ПОДЗЕМЕЛЬЯ. ПОБЕДА!");
            break;
        }

        // После каждого действия нас монстр делает два шага
        if safe_open {
            for _ in 0..2 {
                monster_pos = move_monster(monster_pos, &player, &doors);
                if monster_pos == (player.x as isize, player.y as isize) {
                    break;
                }
            }
        }
        if safe_open && monster_pos == (player.x as isize, player.y as isize) {
            println!("\nМОНСТР НАСТИГ ТЕБЯ. ИГРА ОКОНЧЕНА.");
            show(&player, &doors, monster_pos, safe_open, key_found, key_selected, exit_open, note_read, map_found, map_visible, inventory_open, side_view);
            break;
        }

        show(&player, &doors, monster_pos, safe_open, key_found, key_selected, exit_open, note_read, map_found, map_visible, inventory_open, side_view);
    }
}
