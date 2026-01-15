// Encoding detection and conversion module

pub mod convert;
pub mod detect;

pub use convert::convert_to_utf8;
pub use detect::detect_encoding;
