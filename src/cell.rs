use std::cell::UnsafeCell;

pub struct Cell<T> {
    value: UnsafeCell<T>,
}

// implied by UnsafeCell
// impl<T> !Sync for Cell<T> {}

// tricks compiler
// unsafe impl<T> Sync for Cell<T> {}

impl<T> Cell<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: UnsafeCell::new(value),
        }
    }

    pub fn set(&self, value: T) {
        // SAFETY: we know no one else is concurrently mutating self.value because it's !Sync
        // SAFETY: we know we are not invalidating any references because we never give any
        unsafe {
            *self.value.get() = value;
        }
    }

    pub fn get(&self) -> T
    where
        T: Copy,
    {
        // SAFETY: we know no one else is modifying this value because only
        // this thread can mutate it (it's !Sync), and it's executing this function instead
        unsafe { *self.value.get() }
    }
}

#[cfg(test)]
mod test {
    use super::Cell;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn bad() {
        let x = Arc::new(Cell::new(42));
        let x2 = Arc::clone(&x);
        thread::spawn(|| x.set(1));
        thread::spawn(|| x2.set(2));
    }

    // fn bad2() {
    //     let x = Cell::new(vec![42]);
    //     let first = &x.get()[0];
    //     x.set(vec![]);
    // }
}
