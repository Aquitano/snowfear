//! A world seed must mean the same thing on 32-bit WebAssembly and 64-bit
//! desktops. fastrand's usize, choice and shuffle all use the pointer width.
//! Always draw the 64-bit index, preserving existing desktop seeds.
pub trait Dice {
    fn index(&mut self, count: usize) -> usize;

    fn draw<I: IntoIterator>(&mut self, items: I) -> Option<I::Item>
    where
        I::IntoIter: ExactSizeIterator,
    {
        let mut items = items.into_iter();
        let count = items.len();
        if count == 0 {
            return None;
        }
        items.nth(self.index(count))
    }

    fn mix<T>(&mut self, items: &mut [T]) {
        for i in 1..items.len() {
            items.swap(i, self.index(i + 1));
        }
    }
}

impl Dice for fastrand::Rng {
    fn index(&mut self, count: usize) -> usize {
        self.u64(..count as u64) as usize
    }
}
