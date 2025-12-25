use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    String(StringValue),
    Regex(RegexValue),
    Glob(GlobValue),
    Range(RangeValue),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StringValue {
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegexValue {
    pub pattern: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GlobValue {
    pub pattern: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RangeValue {
    pub start: Option<String>,
    pub end: Option<String>,
}

impl StringValue {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}

impl RegexValue {
    pub fn new(pattern: String) -> Self {
        Self { pattern }
    }
}

impl GlobValue {
    pub fn new(pattern: String) -> Self {
        Self { pattern }
    }
}

impl RangeValue {
    pub fn new(start: Option<String>, end: Option<String>) -> Self {
        Self { start, end }
    }

    /// Check if this is an open-ended range (no start)
    pub fn is_open_start(&self) -> bool {
        self.start.is_none()
    }

    /// Check if this is an open-ended range (no end)
    pub fn is_open_end(&self) -> bool {
        self.end.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_value_new() {
        let val = StringValue::new("hello".to_string());
        assert_eq!(val.value, "hello");
    }

    #[test]
    fn test_regex_value_new() {
        let val = RegexValue::new(r"\d+".to_string());
        assert_eq!(val.pattern, r"\d+");
    }

    #[test]
    fn test_glob_value_new() {
        let val = GlobValue::new("**/*.rs".to_string());
        assert_eq!(val.pattern, "**/*.rs");
    }

    #[test]
    fn test_range_value_new() {
        let val = RangeValue::new(Some("10".to_string()), Some("100".to_string()));
        assert_eq!(val.start, Some("10".to_string()));
        assert_eq!(val.end, Some("100".to_string()));
    }

    #[test]
    fn test_range_value_open_start() {
        let val = RangeValue::new(None, Some("100".to_string()));
        assert!(val.is_open_start());
        assert!(!val.is_open_end());
    }

    #[test]
    fn test_range_value_open_end() {
        let val = RangeValue::new(Some("10".to_string()), None);
        assert!(!val.is_open_start());
        assert!(val.is_open_end());
    }

    #[test]
    fn test_value_variants() {
        let string_val = Value::String(StringValue::new("test".to_string()));
        assert!(matches!(string_val, Value::String(_)));

        let regex_val = Value::Regex(RegexValue::new(r"^\d+$".to_string()));
        assert!(matches!(regex_val, Value::Regex(_)));

        let glob_val = Value::Glob(GlobValue::new("*.txt".to_string()));
        assert!(matches!(glob_val, Value::Glob(_)));

        let range_val = Value::Range(RangeValue::new(Some("1".to_string()), Some("10".to_string())));
        assert!(matches!(range_val, Value::Range(_)));
    }

    #[test]
    fn test_value_clone() {
        let val = Value::String(StringValue::new("test".to_string()));
        let cloned = val.clone();
        assert_eq!(val, cloned);
    }

    #[test]
    fn test_string_value_serialization() {
        let val = StringValue::new("test".to_string());
        let json = serde_json::to_string(&val).unwrap();
        let deserialized: StringValue = serde_json::from_str(&json).unwrap();
        assert_eq!(val, deserialized);
    }

    #[test]
    fn test_regex_value_serialization() {
        let val = RegexValue::new(r"test\d+".to_string());
        let json = serde_json::to_string(&val).unwrap();
        let deserialized: RegexValue = serde_json::from_str(&json).unwrap();
        assert_eq!(val, deserialized);
    }

    #[test]
    fn test_glob_value_serialization() {
        let val = GlobValue::new("**/*.rs".to_string());
        let json = serde_json::to_string(&val).unwrap();
        let deserialized: GlobValue = serde_json::from_str(&json).unwrap();
        assert_eq!(val, deserialized);
    }

    #[test]
    fn test_range_value_serialization() {
        let val = RangeValue::new(Some("100kb".to_string()), Some("1mb".to_string()));
        let json = serde_json::to_string(&val).unwrap();
        let deserialized: RangeValue = serde_json::from_str(&json).unwrap();
        assert_eq!(val, deserialized);
    }

    #[test]
    fn test_value_enum_serialization() {
        let val = Value::Glob(GlobValue::new("src/**/*.ts".to_string()));
        let json = serde_json::to_string(&val).unwrap();
        let deserialized: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(val, deserialized);
    }
}
