use raylib::prelude::*;

const SCREEN_WIDTH: i32 = 520;
const SCREEN_HEIGHT: i32 = 600;

const COLOR_BACKGROUND: Color = Color::new(244, 236, 216, 255);
const COLOR_TEXT: Color = Color::new(59, 47, 30, 255);
const COLOR_BORDER: Color = Color::new(138, 109, 59, 255);
const COLOR_CELL: Color = Color::new(227, 201, 143, 255);
const COLOR_BUTTON: Color = Color::new(239, 224, 187, 255);
const COLOR_HOT: Color = Color::new(228, 87, 46, 255);
const COLOR_WARM: Color = Color::new(243, 167, 18, 255);
const COLOR_COLD: Color = Color::new(127, 183, 190, 255);
const COLOR_FOUND: Color = Color::new(41, 163, 41, 255);

const BOARD_CELLS: usize = 5; // cells per side

const CELL_SIZE: i32 = 80;
const CELL_GAP: i32 = 6;
const BOARD_TOP: i32 = 80;
const BOARD_SIZE: i32 = BOARD_CELLS as i32 * CELL_SIZE + (BOARD_CELLS as i32 - 1) * CELL_GAP; // pixels per side
const BOARD_LEFT: i32 = (SCREEN_WIDTH - BOARD_SIZE) / 2;

const RESTART_BUTTON_REC: Rectangle = Rectangle {
  x: (SCREEN_WIDTH - 160) as f32 / 2.0,
  y: (BOARD_TOP + BOARD_SIZE + 30) as f32,
  width: 160.0,
  height: 44.0,
};

#[derive(PartialEq)]
enum GameState {
  Playing,
  Loss,
  Won,
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum BoardType {
  None,  // Not selected
  Cold,  // selected but not near target
  Warm,  // select and close to target
  Hot,   // selected and near target
  Found, // selected and on target
  Here,  // player did not find treasure in time
}

impl BoardType {
  const fn color(&self) -> Color {
    match self {
      BoardType::None => COLOR_CELL,
      BoardType::Cold => COLOR_COLD,
      BoardType::Warm => COLOR_WARM,
      BoardType::Hot => COLOR_HOT,
      BoardType::Found => COLOR_FOUND,
      BoardType::Here => COLOR_FOUND,
    }
  }

  const fn label(&self) -> &'static str {
    match self {
      BoardType::None => "",
      BoardType::Cold => "Cold",
      BoardType::Warm => "Warm",
      BoardType::Hot => "Hot",
      BoardType::Found => "Found",
      BoardType::Here => "Here",
    }
  }
}

#[derive(PartialEq)]
struct Point {
  row: i8,
  col: i8,
}

impl Point {
  const fn new(row: i8, col: i8) -> Point {
    Point { row, col }
  }
}

/// Screen rectangle of the cell at `row`, `col`.
fn cell_rect(row: usize, col: usize) -> Rectangle {
  let x = (col as f32) * ((CELL_SIZE + CELL_GAP) as f32);
  let y = (row as f32) * ((CELL_SIZE + CELL_GAP) as f32);

  Rectangle::new(
    x + (BOARD_LEFT as f32),
    y + (BOARD_TOP as f32),
    CELL_SIZE as f32,
    CELL_SIZE as f32,
  )
}

fn draw_centered_text(
  d: &mut RaylibDrawHandle,
  text: &str,
  center_x: i32,
  center_y: i32,
  font_size: i32,
  color: Color,
) {
  // The default font's glyphs are font_size pixels tall.
  let width = d.measure_text(text, font_size);
  d.draw_text(
    text,
    center_x - width / 2,
    center_y - font_size / 2,
    font_size,
    color,
  );
}

fn restart_button(d: &mut RaylibDrawHandle, hovered: bool) -> bool {
  d.draw_rectangle_rounded(
    RESTART_BUTTON_REC,
    0.25,
    8,
    if hovered { COLOR_CELL } else { COLOR_BUTTON },
  );

  d.draw_rectangle_rounded_lines_ex(RESTART_BUTTON_REC, 0.25, 8, 2.0, COLOR_BORDER);

  draw_centered_text(
    d,
    "Play Again",
    (RESTART_BUTTON_REC.x + RESTART_BUTTON_REC.width / 2.0) as i32,
    (RESTART_BUTTON_REC.y + RESTART_BUTTON_REC.height / 2.0) as i32,
    20,
    COLOR_TEXT,
  );

  hovered && d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
}

fn main() {
  let (mut rl, thread) = raylib::init()
    .size(SCREEN_WIDTH, SCREEN_HEIGHT)
    .title("Treasure Hunt")
    .build();
  rl.set_target_fps(60);

  let mut board = [[BoardType::None; BOARD_CELLS]; BOARD_CELLS];
  let mut game_state = GameState::Playing;
  let mut digs_left = 5;
  let mut treasure = Point {
    row: rl.get_random_value::<i32>(0..=BOARD_CELLS as i32 - 1) as i8,
    col: rl.get_random_value::<i32>(0..=BOARD_CELLS as i32 - 1) as i8,
  };

  while !rl.window_should_close() {
    //// Update
    let mut hover_point = Point::new(-1, -1);

    let mouse_pos = rl.get_mouse_position();
    for row in 0..BOARD_CELLS {
      for col in 0..BOARD_CELLS {
        if cell_rect(row, col).check_collision_point_rec(mouse_pos) {
          hover_point.row = row as i8;
          hover_point.col = col as i8;

          break;
        }
      }

      if hover_point.row != -1 {
        break;
      }
    }

    let over_button = RESTART_BUTTON_REC.check_collision_point_rec(mouse_pos);

    match game_state {
      GameState::Playing => {
        if hover_point.row != -1
          && board[hover_point.row as usize][hover_point.col as usize] == BoardType::None
          && rl.is_mouse_button_released(MouseButton::MOUSE_BUTTON_LEFT)
        {
          digs_left -= 1;

          let d = (hover_point.row - treasure.row).abs() + (hover_point.col - treasure.col).abs();
          board[hover_point.row as usize][hover_point.col as usize] = match d {
            0 => BoardType::Found,
            1 => BoardType::Hot,
            2..=3 => BoardType::Warm,
            _ => BoardType::Cold,
          };

          if d == 0 {
            game_state = GameState::Won;
          }

          if game_state == GameState::Playing && digs_left <= 0 {
            board[treasure.row as usize][treasure.col as usize] = BoardType::Here;
            game_state = GameState::Loss;
          }
        }
      }
      _ => {}
    }

    //// Draw
    let mut d = rl.begin_drawing(&thread);
    d.clear_background(COLOR_BACKGROUND);

    if game_state != GameState::Playing && restart_button(&mut d, over_button) {
      game_state = GameState::Playing;
      board.as_flattened_mut().fill(BoardType::None);
      digs_left = 5;

      treasure.col = d.get_random_value::<i32>(0..=BOARD_CELLS as i32 - 1) as i8;
      treasure.row = d.get_random_value::<i32>(0..=BOARD_CELLS as i32 - 1) as i8;
    }

    d.draw_text("Treasure Hunt", 144, 10, 30, COLOR_TEXT);

    match game_state {
      GameState::Playing => {
        d.draw_text(&format!("Digs Left: {digs_left}"), 202, 50, 20, COLOR_TEXT);
      }
      GameState::Loss => {
        d.draw_text("You ran out of digs", 160, 50, 20, COLOR_TEXT);
      }
      GameState::Won => {
        d.draw_text("You found the treasure!", 135, 50, 20, COLOR_TEXT);
      }
    }

    for row in 0..BOARD_CELLS {
      let is_hover_row = row as i8 == hover_point.row;
      for col in 0..BOARD_CELLS {
        let cell = board[row][col];
        let mut color = cell.color();
        if is_hover_row && hover_point.col == (col as i8) {
          color.r += 10;
          color.g += 10;
          color.b += 10;
        }

        let rect = cell_rect(row, col);
        d.draw_rectangle_rounded(rect, 0.2, 8, color);

        if cell != BoardType::None {
          draw_centered_text(
            &mut d,
            cell.label(),
            (rect.x + rect.width / 2.0) as i32,
            (rect.y + rect.height / 2.0) as i32,
            20,
            COLOR_TEXT,
          );
        }
      }
    }
  }
}
