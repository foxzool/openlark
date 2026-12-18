/// 可验证特质
pub trait Validatable {
    /// 检查是否为空或空白
    fn is_empty_trimmed(&self) -> bool;
}

impl Validatable for &str {
    fn is_empty_trimmed(&self) -> bool {
        self.trim().is_empty()
    }
}

impl Validatable for String {
    fn is_empty_trimmed(&self) -> bool {
        self.trim().is_empty()
    }
}

impl<T: Validatable> Validatable for &T {
    fn is_empty_trimmed(&self) -> bool {
        (*self).is_empty_trimmed()
    }
}

impl<T> Validatable for Vec<T> {
    fn is_empty_trimmed(&self) -> bool {
        self.is_empty()
    }
}

impl<T> Validatable for &[T] {
    fn is_empty_trimmed(&self) -> bool {
        self.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slice_and_vec_empty_trimmed() {
        let empty: &[u8] = &[];
        let filled: &[u8] = &[1];
        assert!(empty.is_empty_trimmed());
        assert!(!filled.is_empty_trimmed());
        assert!(Vec::<u8>::new().is_empty_trimmed());
        assert!(!vec![1u8].is_empty_trimmed());
        assert!("  ".is_empty_trimmed());
        assert!(String::from(" ").is_empty_trimmed());
        let text = "ok";
        assert!(!Validatable::is_empty_trimmed(&&text));
    }
}
