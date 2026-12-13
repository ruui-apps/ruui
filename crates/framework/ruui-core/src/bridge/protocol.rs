

pub struct WidgetId(pub u64);
pub struct EventId(pub u64);

pub trait NativeComponent {
    fn create() -> Self;
}

