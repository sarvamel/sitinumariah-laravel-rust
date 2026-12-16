//! Integration tests for the public numariah conversion functions.

use sitinumariah_laravel::{
    NumariahError, NumariahLocale, NumariahOptions, numariah, numariah_desimal, numariah_desimal_with, numariah_with,
};

#[test]
fn locked_integer_examples() {
    let cases: [(i64, &str); 29] = [
        (0, "Nol"),
        (1, "Satu"),
        (10, "Sepuluh"),
        (11, "Sebelas"),
        (19, "Sembilan belas"),
        (20, "Dua puluh"),
        (99, "Sembilan puluh sembilan"),
        (100, "Seratus"),
        (101, "Seratus satu"),
        (110, "Seratus sepuluh"),
        (115, "Seratus lima belas"),
        (200, "Dua ratus"),
        (999, "Sembilan ratus sembilan puluh sembilan"),
        (1000, "Seribu"),
        (1001, "Seribu satu"),
        (1100, "Seribu seratus"),
        (2000, "Dua ribu"),
        (10000, "Sepuluh ribu"),
        (100000, "Seratus ribu"),
        (1000000, "Satu juta"),
        (1500000, "Satu juta lima ratus ribu"),
        (1000000000, "Satu miliar"),
        (1000000000000, "Satu triliun"),
        (1000000000000000, "Satu kuadriliun"),
        (1000000000000000000, "Satu kuantiliun"),
        (-5, "Minus lima"),
        (-1000, "Minus seribu"),
        (
            i64::MAX,
            "Sembilan kuantiliun dua ratus dua puluh tiga kuadriliun tiga ratus tujuh puluh \
             dua triliun tiga puluh enam miliar delapan ratus lima puluh empat juta tujuh \
             ratus tujuh puluh lima ribu delapan ratus tujuh",
        ),
        (
            i64::MIN,
            "Minus sembilan kuantiliun dua ratus dua puluh tiga kuadriliun tiga ratus tujuh \
             puluh dua triliun tiga puluh enam miliar delapan ratus lima puluh empat juta \
             tujuh ratus tujuh puluh lima ribu delapan ratus delapan",
        ),
    ];

    for (value, expected) in cases {
        assert_eq!(numariah(value), expected, "numariah({value})");
    }
}

#[test]
fn lowercase_option_covers_every_letter_after_the_first() {
    let options = NumariahOptions {
        capitalize_first: false,
        ..NumariahOptions::default()
    };

    assert_eq!(numariah_with(100, options), "seratus");
    assert_eq!(numariah_with(-1000, options), "minus seribu");
    assert_eq!(numariah_desimal_with(1.5, options).unwrap(), "satu koma lima");
}

#[test]
fn default_options_match_the_convenience_functions() {
    for value in [0_i64, 100, -1000, 1500000, i64::MAX] {
        assert_eq!(
            numariah_with(value, NumariahOptions::default()),
            numariah(value),
            "options for {value}"
        );
    }

    let explicit = NumariahOptions {
        locale: NumariahLocale::Indonesian,
        ..NumariahOptions::default()
    };
    assert_eq!(numariah_with(100, explicit), numariah(100));
    assert_eq!(
        numariah_desimal_with(1.5, explicit).unwrap(),
        numariah_desimal(1.5).unwrap()
    );
}

#[test]
fn locked_decimal_examples() {
    let cases: [(f64, &str); 7] = [
        (1.5, "Satu koma lima"),
        (0.5, "Nol koma lima"),
        (1.05, "Satu koma nol lima"),
        (0.25, "Nol koma dua lima"),
        (2.675, "Dua koma enam tujuh lima"),
        (-2.25, "Minus dua koma dua lima"),
        (2.0, "Dua"),
    ];

    for (value, expected) in cases {
        assert_eq!(numariah_desimal(value).unwrap(), expected, "numariah_desimal({value})");
    }
}

#[test]
fn decimal_zero_and_negative_zero_spell_nol() {
    assert_eq!(numariah_desimal(0.0).unwrap(), "Nol");
    assert_eq!(numariah_desimal(-0.0).unwrap(), "Nol");
    assert_eq!(numariah_desimal(-0.5).unwrap(), "Minus nol koma lima");
}

#[test]
fn non_finite_decimals_are_rejected() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(numariah_desimal(value), Err(NumariahError::NotFinite));
    }
}

#[test]
fn out_of_range_decimals_are_rejected() {
    assert_eq!(
        numariah_desimal(9_223_372_036_854_775_808.0),
        Err(NumariahError::OutOfRange)
    );
    assert_eq!(numariah_desimal(-1.0e21), Err(NumariahError::OutOfRange));
}
