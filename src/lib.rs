#![no_std]

#[cfg(feature = "std")]
extern crate std;

extern crate alloc;

use alloc::borrow::Cow;
use alloc::string::String;

const TRUTHS: [&str; 15] = ["1", "on", "t", "true", "y", "yes", "e", "enable", "enabled", "active", "ok", "okay", "success", "positive", "+"];

const FALSEHOODS: [&str; 15] = ["0", "off", "f", "false", "n", "no", "d", "disable", "disabled", "inactive", "fail", "failure", "error", "negative", "-"];

pub trait Truthful {
    fn is_true(&self) -> bool;
    fn is_false(&self) -> bool;
}

impl<T: Truthful + ?Sized> Truthful for &T {
    fn is_true(&self) -> bool {
        (**self).is_true()
    }

    fn is_false(&self) -> bool {
        (**self).is_false()
    }
}

impl Truthful for str {
    fn is_true(&self) -> bool {
        let lower = self.to_lowercase();
        TRUTHS.contains(&lower.as_str())
    }

    fn is_false(&self) -> bool {
        let lower = self.to_lowercase();
        FALSEHOODS.contains(&lower.as_str())
    }
}

impl Truthful for String {
    fn is_true(&self) -> bool {
        self.as_str().is_true()
    }

    fn is_false(&self) -> bool {
        self.as_str().is_false()
    }
}

impl<'a> Truthful for Cow<'a, str> {
    fn is_true(&self) -> bool {
        self.as_ref().is_true()
    }

    fn is_false(&self) -> bool {
        self.as_ref().is_false()
    }
}

impl<T: Truthful> Truthful for Option<T> {
    fn is_true(&self) -> bool {
        self.as_ref().is_some_and(|val| val.is_true())
    }

    fn is_false(&self) -> bool {
        self.as_ref().is_some_and(|val| val.is_false())
    }
}

#[cfg(feature = "std")]
mod os_impls {
    use super::Truthful;

    impl Truthful for std::ffi::OsStr {
        fn is_true(&self) -> bool {
            self.to_str().is_some_and(|val: &str| val.is_true())
        }

        fn is_false(&self) -> bool {
            self.to_str().is_some_and(|val: &str| val.is_false())
        }
    }

    impl Truthful for std::ffi::OsString {
        fn is_true(&self) -> bool {
            self.as_os_str().is_true()
        }

        fn is_false(&self) -> bool {
            self.as_os_str().is_false()
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::borrow::Cow;
    use std::ffi::{OsStr, OsString};

    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("1")]
    #[case("on")]
    #[case("t")]
    #[case("true")]
    #[case("y")]
    #[case("yes")]
    #[case("enable")]
    #[case("enabled")]
    #[case("active")]
    #[case("ok")]
    #[case("okay")]
    #[case("success")]
    #[case("positive")]
    #[case("e")]
    #[case("+")]
    #[case("TRUE")]
    #[case("True")]
    #[case("tRuE")]
    #[case("YES")]
    #[case("Yes")]
    #[case("yEs")]
    #[case("ON")]
    #[case("On")]
    #[case("oN")]
    #[case("ENABLED")]
    #[case("eNaBlEd")]
    #[case("Active")]
    #[case("ACTIVE")]
    #[case("OK")]
    #[case("Okay")]
    #[case("SUCCESS")]
    #[case("POSITIVE")]
    #[case("E")]
    fn truth_values(#[case] input: &str) {
        assert!(input.is_true(), "{input} should be true");
        assert!(!input.is_false(), "{input} should not be false");
    }

    #[rstest]
    #[case("0")]
    #[case("off")]
    #[case("f")]
    #[case("false")]
    #[case("n")]
    #[case("no")]
    #[case("disable")]
    #[case("disabled")]
    #[case("inactive")]
    #[case("fail")]
    #[case("failure")]
    #[case("error")]
    #[case("negative")]
    #[case("d")]
    #[case("-")]
    #[case("FALSE")]
    #[case("False")]
    #[case("fAlSe")]
    #[case("NO")]
    #[case("No")]
    #[case("nO")]
    #[case("OFF")]
    #[case("Off")]
    #[case("oFf")]
    #[case("DISABLED")]
    #[case("dIsAbLeD")]
    #[case("Inactive")]
    #[case("INACTIVE")]
    #[case("FAIL")]
    #[case("FAILURE")]
    #[case("ERROR")]
    #[case("NEGATIVE")]
    #[case("D")]
    fn false_values(#[case] input: &str) {
        assert!(input.is_false(), "{input} should be false");
        assert!(!input.is_true(), "{input} should not be true");
    }

    #[rstest]
    #[case("banana")]
    #[case("maybe")]
    #[case("2")]
    #[case("")]
    #[case(" ")]
    #[case("yesno")]
    fn unknown_values(#[case] input: &str) {
        assert!(!input.is_true(), "{input} should not be true");
        assert!(!input.is_false(), "{input} should not be false");
    }

    #[test]
    fn string_impl_matches_str() {
        let owned = String::from("yes");
        assert!(owned.is_true());
        assert!(!owned.is_false());

        let owned = String::from("no");
        assert!(owned.is_false());
        assert!(!owned.is_true());
    }

    #[test]
    fn ref_string_delegates() {
        let owned = String::from("yes");
        let reference: &String = &owned;
        assert!(reference.is_true());
        assert!(!reference.is_false());
    }

    #[test]
    fn ref_str_delegates() {
        let val: &&str = &"true";
        assert!(val.is_true());
        assert!(!val.is_false());
    }

    #[test]
    fn cow_borrowed_delegates() {
        let cow: Cow<'_, str> = Cow::Borrowed("true");
        assert!(cow.is_true());
        assert!(!cow.is_false());
    }

    #[test]
    fn cow_owned_delegates() {
        let cow: Cow<'_, str> = Cow::Owned(String::from("false"));
        assert!(cow.is_false());
        assert!(!cow.is_true());
    }

    #[test]
    fn option_none_is_neither() {
        let none: Option<&str> = None;
        assert!(!none.is_true());
        assert!(!none.is_false());
    }

    #[test]
    fn option_some_delegates() {
        let some_true: Option<&str> = Some("yes");
        assert!(some_true.is_true());
        assert!(!some_true.is_false());

        let some_false: Option<&str> = Some("no");
        assert!(some_false.is_false());
        assert!(!some_false.is_true());

        let some_unknown: Option<&str> = Some("banana");
        assert!(!some_unknown.is_true());
        assert!(!some_unknown.is_false());
    }

    #[test]
    fn osstr_true() {
        let val = OsStr::new("yes");
        assert!(val.is_true());
        assert!(!val.is_false());
    }

    #[test]
    fn osstr_false() {
        let val = OsStr::new("no");
        assert!(val.is_false());
        assert!(!val.is_true());
    }

    #[test]
    fn osstr_unknown() {
        let val = OsStr::new("banana");
        assert!(!val.is_true());
        assert!(!val.is_false());
    }

    #[test]
    fn osstring_delegates() {
        let val = OsString::from("true");
        assert!(val.is_true());
        assert!(!val.is_false());
    }

    #[test]
    fn ref_osstr_delegates() {
        let val = OsStr::new("yes");
        let reference: &OsStr = val;
        assert!(reference.is_true());
    }

    #[test]
    fn ref_osstring_delegates() {
        let val = OsString::from("no");
        let reference: &OsString = &val;
        assert!(reference.is_false());
    }
}
