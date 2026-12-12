// !!! YOUR SOLUTION DOES NOT GO HERE !!!
// This file is not graded. Write your solution in `src/split.rs`.

#[cfg(test)]
mod tests {
    use crate::split::*;

    #[test]
    fn default_dies_first() {
        let line = String::from("verbose");
        let key;
        {
            let default = String::from("true");
            let (k, v) = split_pair(&line, "=", &default);
            assert_eq!(v, "true");
            key = k;
        }
        assert_eq!(key, "verbose");
    }

    #[test]
    fn sep_dies_first() {
        let line = String::from("level=3");
        let default = String::from("0");
        let k;
        let v;
        {
            let sep = String::from("=");
            let r = split_pair(&line, &sep, &default);
            k = r.0;
            v = r.1;
        }
        assert_eq!((k, v), ("level", "3"));
    }
}
