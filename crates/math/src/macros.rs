#[macro_export]
macro_rules! apply_zipped {
    ($func:expr, $($vec:expr),+ ) => {
        {
            let len = [$($vec.len()),+][0];
            (0..len)
                .map(|i| $func($($vec[i]),+))
                .collect::<Vec<_>>()
        }
    };
}
