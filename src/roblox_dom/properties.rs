/// A simplified representation of a Roblox property value.
/// Only the variants that are commonly needed at runtime are modelled in
/// detail; everything else is stored as `Other` to keep the conversion cheap.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum PropertyValue {
    String(String),
    Bool(bool),
    Int(i64),
    Float(f64),
    Other,
}
