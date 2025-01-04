#[derive(Debug, Clone, Default)]
pub struct Context {
    pub count: u32,
}

impl Context {
    pub fn new() -> Context {
        Context { count: 0 }
    }
}
