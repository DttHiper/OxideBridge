fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_multiply() {
        assert_eq!(multiply(3, 4), 12);
        assert_ne!(multiply(3, 4), 10);
        assert!(multiply(0, 99) == 0);
    }
}
