pub(crate) fn trim_one_leading_space(line: &str) -> &str {
    line.strip_prefix(' ').unwrap_or(line)
}

#[cfg(test)]
mod tests {
    #[test]
    fn trims_only_one_leading_space() {
        assert_eq!(super::trim_one_leading_space(" text"), "text");
        assert_eq!(super::trim_one_leading_space("  text"), " text");
        assert_eq!(super::trim_one_leading_space("text"), "text");
        assert_eq!(super::trim_one_leading_space("\ttext"), "\ttext");
    }
}
