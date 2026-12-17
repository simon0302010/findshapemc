use crate::Range;

pub struct Vec2 {
    offset_x: i32,
    offset_y: i32,
    inner: Vec<Vec<i32>>,
}

impl Vec2 {
    // Creates a new 2D vector. Ranges are inclusive.
    pub fn new(range_x: Range, range_y: Range) -> Self {
        let offset_x = range_x.low.min(range_x.high);
        let offset_y = range_y.low.min(range_y.high);

        let inner = vec![
            vec![0; (range_y.high - range_y.low).abs() as usize + 1];
            (range_x.high - range_x.low).abs() as usize + 1
        ];

        Self {
            offset_x,
            offset_y,
            inner,
        }
    }

    // Inserts `value`. Returns false if index out of range.
    pub fn put(&mut self, x: i32, y: i32, value: i32) -> bool {
        let x = x - self.offset_x;
        let y = y - self.offset_y;
        if x < 0 || y < 0 {
            return false;
        }

        if x as usize <= self.inner.len() && y as usize <= self.inner[x as usize].len() {
            self.inner[x as usize][y as usize] = value;
        }

        true
    }

    pub fn get(&self, x: i32, y: i32) -> Option<i32> {
        let x = x - self.offset_x;
        let y = y - self.offset_y;
        if x < 0 || y < 0 {
            return None;
        }

        self.inner.get(x as usize).and_then(|array| array.get(y as usize)).map(|v| v.clone())
    }
}
