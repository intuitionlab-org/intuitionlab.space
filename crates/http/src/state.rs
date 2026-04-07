#[derive(Clone)]
pub struct HttpState {
    pub backend: intuitionlab_core::AppBackend,
}

impl HttpState {
    pub fn new(backend: intuitionlab_core::AppBackend) -> Self {
        Self { backend }
    }
}
