pub use ruui_macros::{component};
pub use ruui_core::{View, Window};

pub mod prelude {
    pub use crate::{
        component,
        View,
        Window,
        signal
    };
}


// TODO implement this, and possibly move to the core module?
pub struct Signal {

}

pub fn signal<T>(value: T) -> Signal {
    Signal {

    }
}

pub fn run<V: View>(app: fn() -> V) {

}