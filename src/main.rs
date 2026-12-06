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

fn main() {
  let (mut rl, thread) = raylib::init()
    .size(SCREEN_WIDTH, SCREEN_HEIGHT)
    .title("Treasure Hunt")
    .build();
  rl.set_target_fps(60);

  let mut board = [[BoardType::None; BOARD_CELLS]; BOARD_CELLS];
  let treasure_pos = (3, 3);

  while !rl.window_should_close() {
    //// Update
    // Check if mouse is over a cell
    let mut hover_row = -1;
    let mut hover_col = -1;

    let mouse_pos = rl.get_mouse_position();
    for row in 0..BOARD_CELLS {
      for col in 0..BOARD_CELLS {
        if cell_rect(row, col).check_collision_point_rec(mouse_pos) {
          hover_row = row as i32;
          hover_col = col as i32;
        }
      }
    }

    //// Draw
    let mut d = rl.begin_drawing(&thread);
    d.clear_background(COLOR_BACKGROUND);
    d.draw_text("Treasure Hunt", 150, 10, 30, COLOR_TEXT);

    for row in 0..BOARD_CELLS {
      let is_hover_row = row as i32 == hover_row;
      for col in 0..BOARD_CELLS {
        // @TODO: this logic is wrong when I get to hot, warm, cold cells, but this is fine for now
        let mut color = board[row][col].color();
        if is_hover_row && hover_col == (col as i32) {
          color = COLOR_CELL_HOVER;
        }

        d.draw_rectangle_rounded(cell_rect(row, col), 0.2, 8, color);
      }
    }
  }
}
