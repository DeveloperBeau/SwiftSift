use std::cell::Cell;
use std::rc::Rc;

pub struct Handle {
    pub(super) isStaged: bool,
    pub(super) live: Rc<Cell<usize>>,
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.live.set(self.live.get() - 1);
    }
}
