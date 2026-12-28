#[cfg(feature = "log")]
pub mod log;

#[cfg(feature = "types")]
pub use tracing::{debug, error, info, trace, warn};

#[cfg(feature = "types")]
pub mod types {
    pub type Level = tracing::Level;
}

#[cfg(feature = "macro")]
#[macro_export]
macro_rules! log_init_stdout {
    () => {
        let _guard = $crate::log::init(::std::io::stdout());
    };
}
