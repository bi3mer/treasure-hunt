use raylib::prelude::*;

#[derive(Debug, Copy, Clone)]
enum BoardType {
  None,  // Not selected
  Cold,  // selected but not near target
  Hot,   // selected and near target
  Found, // selected and on target
  Here,  // player did not find treasure in time
}

const SCREEN_WIDTH: i32 = 520;
const SCREEN_HEIGHT: i32 = 600;

const COLOR_BACKGROUND: Color = Color::new(244, 236, 216, 255);
const COLOR_TEXT: Color = Color::new(59, 47, 30, 255);
const COLOR_BORDER: Color = Color::new(138, 109, 59, 255);
const COLOR_CELL: Color = Color::new(227, 201, 143, 255);
const COLOR_CELL_HOVER: Color = Color::new(236, 214, 166, 255);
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

impl BoardType {
  const fn color(&self) -> Color {
    match self {
      BoardType::None => COLOR_CELL,
      BoardType::Cold => COLOR_COLD,
      BoardType::Hot => COLOR_HOT,
      BoardType::Found => COLOR_FOUND,
      BoardType::Here => COLOR_WARM,
    }
  }
}

fn main() {
  let (mut rl, thread) = raylib::init()
    .size(SCREEN_WIDTH, SCREEN_HEIGHT)
    .title("Treasure Hunt")
    .build();
  rl.set_target_fps(60);

  let mut board = [[BoardType::None; BOARD_CELLS]; BOARD_CELLS];

  while !rl.window_should_close() {
    // Update

    // Draw
    let mut d = rl.begin_drawing(&thread);
    d.clear_background(COLOR_BACKGROUND);
    d.draw_text("Treasure Hunt", 150, 10, 30, COLOR_TEXT);

    for y in 0..BOARD_CELLS {
      for x in 0..BOARD_CELLS {
        let _x = (x as f32) * ((CELL_SIZE + CELL_GAP) as f32);
        let _y = (y as f32) * ((CELL_SIZE + CELL_GAP) as f32);
        let r = Rectangle::new(
          _x + (BOARD_LEFT as f32),
          _y + (BOARD_TOP as f32),
          CELL_SIZE as f32,
          CELL_SIZE as f32,
        );

        d.draw_rectangle_rounded(r, 0.2, 8, board[y][x].color());
      }
    }
  }
}
