#[macro_use]
extern crate lazy_static;

use std::collections::HashSet;
use std::collections::HashMap;
use std::sync::Mutex;

use wasm_bindgen::prelude::*;

const LIFE_WIDTH: usize = 50;
const LIFE_HEIGHT: usize = 37;
const LIFE_OUTPUT_BUFFER_SIZE: usize = LIFE_WIDTH * LIFE_HEIGHT * 4;
static mut LIFE_OUTPUT_BUFFER: [u8; LIFE_OUTPUT_BUFFER_SIZE] = [0; LIFE_OUTPUT_BUFFER_SIZE];
lazy_static! {
	static ref UNIVERSE: Mutex<HashSet<[usize; 2]>> = Mutex::new(HashSet::new());
}

#[wasm_bindgen]
pub fn get_life_buffer_pointer() -> *const u8 {
  let pointer: *const u8;
  unsafe {
    pointer = LIFE_OUTPUT_BUFFER.as_ptr();
  }

  return pointer;
}

fn set_life_square(y: usize, x: usize, val: bool) {
    let square_number: usize = y * LIFE_WIDTH + x;
    let square_rgba_index: usize = square_number * 4;

    if val {
      unsafe {
        LIFE_OUTPUT_BUFFER[square_rgba_index + 0] = 0x33; // Red
        LIFE_OUTPUT_BUFFER[square_rgba_index + 1] = 0xff; // Green
        LIFE_OUTPUT_BUFFER[square_rgba_index + 2] = 0x33; // Blue
        LIFE_OUTPUT_BUFFER[square_rgba_index + 3] = 255; // Alpha
      }
    } else {
      unsafe {
        LIFE_OUTPUT_BUFFER[square_rgba_index + 0] = 0x28; // Red
        LIFE_OUTPUT_BUFFER[square_rgba_index + 1] = 0x28; // Green
        LIFE_OUTPUT_BUFFER[square_rgba_index + 2] = 0x28; // Blue
        LIFE_OUTPUT_BUFFER[square_rgba_index + 3] = 255; // Alpha
      }
    }
}

#[wasm_bindgen]
pub fn init_life() {
  for y in 0..LIFE_HEIGHT {
    for x in 0..LIFE_WIDTH {
      set_life_square(y, x, false);
    }
  }

  let mut universe = UNIVERSE.lock().unwrap();
  // Gosper glider gun
  universe.insert([5, 1]);
  universe.insert([6, 1]);
  universe.insert([5, 2]);
  universe.insert([6, 2]);
  universe.insert([5, 11]);
  universe.insert([6, 11]);
  universe.insert([7, 11]);
  universe.insert([4, 12]);
  universe.insert([8, 12]);
  universe.insert([3, 13]);
  universe.insert([9, 13]);
  universe.insert([3, 14]);
  universe.insert([9, 14]);
  universe.insert([6, 15]);
  universe.insert([4, 16]);
  universe.insert([8, 16]);
  universe.insert([5, 17]);
  universe.insert([6, 17]);
  universe.insert([7, 17]);
  universe.insert([6, 18]);
  universe.insert([3, 21]);
  universe.insert([4, 21]);
  universe.insert([5, 21]);
  universe.insert([3, 22]);
  universe.insert([4, 22]);
  universe.insert([5, 22]);
  universe.insert([2, 23]);
  universe.insert([6, 23]);
  universe.insert([1, 25]);
  universe.insert([2, 25]);
  universe.insert([6, 25]);
  universe.insert([7, 25]);
  universe.insert([3, 35]);
  universe.insert([4, 35]);
  universe.insert([3, 36]);
  universe.insert([4, 36]);

  for cell in universe.iter() {
    let y = cell[0];
    let x = cell[1];

    set_life_square(y, x, true);
  }
}

#[wasm_bindgen]
pub fn generate_life() {
  let mut neighbors: HashMap<[usize; 2], u8> = HashMap::new();

  let mut universe = UNIVERSE.lock().unwrap();
  for cell in universe.iter() {
    let y = cell[0];
    let x = cell[1];

    let _ = *neighbors.entry([y, x]).or_insert(0);

    if y > 0 {
      if x > 0 {
        *neighbors.entry([y - 1, x - 1]).or_insert(0) += 1;
      }
      *neighbors.entry([y - 1, x]).or_insert(0) += 1;
      if x < LIFE_WIDTH - 1 {
        *neighbors.entry([y - 1, x + 1]).or_insert(0) += 1;
      }
    }

    if x > 0 {
      *neighbors.entry([y, x - 1]).or_insert(0) += 1;
    }
    if x < LIFE_WIDTH - 1 {
      *neighbors.entry([y, x + 1]).or_insert(0) += 1;
    }

    if y < LIFE_HEIGHT - 1 {
      if x > 0 {
        *neighbors.entry([y + 1, x - 1]).or_insert(0) += 1;
      }
      *neighbors.entry([y + 1, x]).or_insert(0) += 1;
      if x < LIFE_WIDTH - 1 {
        *neighbors.entry([y + 1, x + 1]).or_insert(0) += 1;
      }
    }
  }

  for (key, value) in &neighbors {
    let y = key[0];
    let x = key[1];
    let count = *value;

    if count == 3 {
      universe.insert([y, x]);
      set_life_square(y, x, true);
    } else if count != 2 {
      universe.remove(key);
      set_life_square(y, x, false);
    }
  }
}
