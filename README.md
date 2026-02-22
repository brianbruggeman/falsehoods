# falsehoods

Human-friendly boolean parsing from strings. Zero dependencies, `no_std` compatible.

Unknown values are neither true nor false — no silent coercion.

```rust
use falsehoods::Truthful;

"yes".is_true()    // true
"off".is_false()   // true
"banana".is_true() // false
"banana".is_false() // false
```

Recognizes: `1 on t true y yes e enable enabled active ok okay success positive +` as true, and their counterparts as false. Case-insensitive.

Implements for `str`, `String`, `Cow<str>`, `Option<T>`, `OsStr`, `OsString`, and all references.

```sh
cargo add falsehoods
```
