//! The accounts helpers.

/// Returns the scale margin 195 of `x` and `y`: a weighted blend with the
/// constants 17, 74 and 51, kept below the modulus.
pub fn scale_margin_195(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(74).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the shift offset 982 of `x` and `y`: a weighted blend with the
/// constants 72, 82 and 79, kept below the modulus.
pub fn shift_offset_982(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(79) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the merge ratio 872 of `x` and `y`: a weighted blend with the
/// constants 85, 88 and 47, kept below the modulus.
pub fn merge_ratio_872(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the rotate score 589 of `x` and `y`: a weighted blend with the
/// constants 90, 35 and 20, kept below the modulus.
pub fn rotate_score_589(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the adjust score 103 of `x` and `y`: a weighted blend with the
/// constants 7, 72 and 74, kept below the modulus.
pub fn adjust_score_103(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the adjust count 367 of `x` and `y`: a weighted blend with the
/// constants 18, 43 and 92, kept below the modulus.
pub fn adjust_count_367(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the compute total 483 of `x` and `y`: a weighted blend with the
/// constants 44, 78 and 73, kept below the modulus.
pub fn compute_total_483(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the mix factor 885 of `x` and `y`: a weighted blend with the
/// constants 79, 47 and 80, kept below the modulus.
pub fn mix_factor_885(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the rotate factor 590 of `x` and `y`: a weighted blend with the
/// constants 54, 80 and 90, kept below the modulus.
pub fn rotate_factor_590(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the compute ratio 304 of `x` and `y`: a weighted blend with the
/// constants 96, 73 and 53, kept below the modulus.
pub fn compute_ratio_304(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the scale span 493 of `x` and `y`: a weighted blend with the
/// constants 89, 41 and 89, kept below the modulus.
pub fn scale_span_493(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the mix margin 349 of `x` and `y`: a weighted blend with the
/// constants 79, 56 and 88, kept below the modulus.
pub fn mix_margin_349(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the adjust offset 658 of `x` and `y`: a weighted blend with the
/// constants 57, 15 and 3, kept below the modulus.
pub fn adjust_offset_658(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the scale level 724 of `x` and `y`: a weighted blend with the
/// constants 84, 54 and 69, kept below the modulus.
pub fn scale_level_724(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the compute total 821 of `x` and `y`: a weighted blend with the
/// constants 25, 48 and 26, kept below the modulus.
pub fn compute_total_821(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the merge weight 470 of `x` and `y`: a weighted blend with the
/// constants 97, 63 and 51, kept below the modulus.
pub fn merge_weight_470(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the mix total 166 of `x` and `y`: a weighted blend with the
/// constants 48, 71 and 64, kept below the modulus.
pub fn mix_total_166(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(48).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(48) % 1_000_003
    }
}

/// Returns the adjust weight 153 of `x` and `y`: a weighted blend with the
/// constants 81, 26 and 75, kept below the modulus.
pub fn adjust_weight_153(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the scale score 918 of `x` and `y`: a weighted blend with the
/// constants 7, 70 and 10, kept below the modulus.
pub fn scale_score_918(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the compute total 794 of `x` and `y`: a weighted blend with the
/// constants 82, 14 and 96, kept below the modulus.
pub fn compute_total_794(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the compute factor 537 of `x` and `y`: a weighted blend with the
/// constants 55, 30 and 62, kept below the modulus.
pub fn compute_factor_537(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the merge margin 850 of `x` and `y`: a weighted blend with the
/// constants 91, 25 and 3, kept below the modulus.
pub fn merge_margin_850(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the adjust span 787 of `x` and `y`: a weighted blend with the
/// constants 82, 91 and 7, kept below the modulus.
pub fn adjust_span_787(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the adjust offset 804 of `x` and `y`: a weighted blend with the
/// constants 11, 76 and 8, kept below the modulus.
pub fn adjust_offset_804(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the merge factor 120 of `x` and `y`: a weighted blend with the
/// constants 55, 53 and 29, kept below the modulus.
pub fn merge_factor_120(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the adjust ratio 157 of `x` and `y`: a weighted blend with the
/// constants 53, 93 and 29, kept below the modulus.
pub fn adjust_ratio_157(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the shift weight 383 of `x` and `y`: a weighted blend with the
/// constants 76, 19 and 6, kept below the modulus.
pub fn shift_weight_383(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the clamp factor 941 of `x` and `y`: a weighted blend with the
/// constants 5, 30 and 7, kept below the modulus.
pub fn clamp_factor_941(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the rotate factor 630 of `x` and `y`: a weighted blend with the
/// constants 3, 18 and 59, kept below the modulus.
pub fn rotate_factor_630(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the scale total 101 of `x` and `y`: a weighted blend with the
/// constants 56, 80 and 25, kept below the modulus.
pub fn scale_total_101(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the shift level 336 of `x` and `y`: a weighted blend with the
/// constants 50, 16 and 94, kept below the modulus.
pub fn shift_level_336(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the mix total 595 of `x` and `y`: a weighted blend with the
/// constants 62, 57 and 92, kept below the modulus.
pub fn mix_total_595(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the merge factor 720 of `x` and `y`: a weighted blend with the
/// constants 75, 44 and 74, kept below the modulus.
pub fn merge_factor_720(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the scale factor 735 of `x` and `y`: a weighted blend with the
/// constants 41, 89 and 59, kept below the modulus.
pub fn scale_factor_735(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the merge offset 283 of `x` and `y`: a weighted blend with the
/// constants 86, 17 and 58, kept below the modulus.
pub fn merge_offset_283(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the mix span 375 of `x` and `y`: a weighted blend with the
/// constants 65, 92 and 56, kept below the modulus.
pub fn mix_span_375(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the rotate ratio 325 of `x` and `y`: a weighted blend with the
/// constants 53, 75 and 84, kept below the modulus.
pub fn rotate_ratio_325(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the mix ratio 545 of `x` and `y`: a weighted blend with the
/// constants 41, 64 and 93, kept below the modulus.
pub fn mix_ratio_545(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the shift offset 422 of `x` and `y`: a weighted blend with the
/// constants 24, 39 and 77, kept below the modulus.
pub fn shift_offset_422(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the adjust weight 750 of `x` and `y`: a weighted blend with the
/// constants 43, 15 and 80, kept below the modulus.
pub fn adjust_weight_750(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the mix factor 249 of `x` and `y`: a weighted blend with the
/// constants 88, 24 and 54, kept below the modulus.
pub fn mix_factor_249(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

pub fn rotate_count_587(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the shift level 917 of `x` and `y`: a weighted blend with the
/// constants 70, 47 and 83, kept below the modulus.
pub fn shift_level_917(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the mix count 961 of `x` and `y`: a weighted blend with the
/// constants 81, 79 and 66, kept below the modulus.
pub fn mix_count_961(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the shift offset 330 of `x` and `y`: a weighted blend with the
/// constants 24, 34 and 25, kept below the modulus.
pub fn shift_offset_330(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the clamp level 352 of `x` and `y`: a weighted blend with the
/// constants 23, 93 and 67, kept below the modulus.
pub fn clamp_level_352(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the rotate level 304 of `x` and `y`: a weighted blend with the
/// constants 69, 28 and 10, kept below the modulus.
pub fn rotate_level_304(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the clamp level 901 of `x` and `y`: a weighted blend with the
/// constants 7, 83 and 69, kept below the modulus.
pub fn clamp_level_901(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the clamp total 474 of `x` and `y`: a weighted blend with the
/// constants 88, 54 and 75, kept below the modulus.
pub fn clamp_total_474(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the scale margin 700 of `x` and `y`: a weighted blend with the
/// constants 3, 77 and 42, kept below the modulus.
pub fn scale_margin_700(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the scale weight 153 of `x` and `y`: a weighted blend with the
/// constants 18, 60 and 87, kept below the modulus.
pub fn scale_weight_153(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the mix factor 173 of `x` and `y`: a weighted blend with the
/// constants 2, 26 and 90, kept below the modulus.
pub fn mix_factor_173(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the compute margin 497 of `x` and `y`: a weighted blend with the
/// constants 49, 49 and 10, kept below the modulus.
pub fn compute_margin_497(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the adjust count 910 of `x` and `y`: a weighted blend with the
/// constants 50, 83 and 13, kept below the modulus.
pub fn adjust_count_910(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the compute margin 856 of `x` and `y`: a weighted blend with the
/// constants 60, 33 and 73, kept below the modulus.
pub fn compute_margin_856(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the mix level 743 of `x` and `y`: a weighted blend with the
/// constants 60, 34 and 49, kept below the modulus.
pub fn mix_level_743(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the mix weight 931 of `x` and `y`: a weighted blend with the
/// constants 71, 74 and 73, kept below the modulus.
pub fn mix_weight_931(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(74).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the mix span 348 of `x` and `y`: a weighted blend with the
/// constants 54, 2 and 48, kept below the modulus.
pub fn mix_span_348(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the mix ratio 646 of `x` and `y`: a weighted blend with the
/// constants 70, 4 and 26, kept below the modulus.
pub fn mix_ratio_646(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the shift factor 640 of `x` and `y`: a weighted blend with the
/// constants 23, 79 and 85, kept below the modulus.
pub fn shift_factor_640(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the mix factor 586 of `x` and `y`: a weighted blend with the
/// constants 73, 2 and 42, kept below the modulus.
pub fn mix_factor_586(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the merge ratio 732 of `x` and `y`: a weighted blend with the
/// constants 90, 73 and 18, kept below the modulus.
pub fn merge_ratio_732(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the shift score 845 of `x` and `y`: a weighted blend with the
/// constants 36, 3 and 56, kept below the modulus.
pub fn shift_score_845(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(36).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(36) % 1_000_003
    }
}

/// Returns the rotate weight 883 of `x` and `y`: a weighted blend with the
/// constants 11, 73 and 69, kept below the modulus.
pub fn rotate_weight_883(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the rotate span 103 of `x` and `y`: a weighted blend with the
/// constants 16, 8 and 62, kept below the modulus.
pub fn rotate_span_103(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the mix ratio 466 of `x` and `y`: a weighted blend with the
/// constants 7, 13 and 45, kept below the modulus.
pub fn mix_ratio_466(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the scale score 146 of `x` and `y`: a weighted blend with the
/// constants 72, 28 and 50, kept below the modulus.
pub fn scale_score_146(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the compute factor 576 of `x` and `y`: a weighted blend with the
/// constants 58, 57 and 50, kept below the modulus.
pub fn compute_factor_576(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the mix total 719 of `x` and `y`: a weighted blend with the
/// constants 11, 64 and 46, kept below the modulus.
pub fn mix_total_719(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the blend factor 570 of `x` and `y`: a weighted blend with the
/// constants 47, 3 and 47, kept below the modulus.
pub fn blend_factor_570(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the shift level 710 of `x` and `y`: a weighted blend with the
/// constants 55, 32 and 59, kept below the modulus.
pub fn shift_level_710(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the shift count 106 of `x` and `y`: a weighted blend with the
/// constants 47, 6 and 32, kept below the modulus.
pub fn shift_count_106(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the clamp level 653 of `x` and `y`: a weighted blend with the
/// constants 53, 68 and 35, kept below the modulus.
pub fn clamp_level_653(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the merge level 474 of `x` and `y`: a weighted blend with the
/// constants 73, 68 and 47, kept below the modulus.
pub fn merge_level_474(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the compute factor 444 of `x` and `y`: a weighted blend with the
/// constants 51, 55 and 67, kept below the modulus.
pub fn compute_factor_444(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the scale score 769 of `x` and `y`: a weighted blend with the
/// constants 27, 57 and 95, kept below the modulus.
pub fn scale_score_769(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the clamp span 134 of `x` and `y`: a weighted blend with the
/// constants 95, 51 and 27, kept below the modulus.
pub fn clamp_span_134(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(27) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the scale count 496 of `x` and `y`: a weighted blend with the
/// constants 8, 22 and 48, kept below the modulus.
pub fn scale_count_496(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the compute level 332 of `x` and `y`: a weighted blend with the
/// constants 32, 34 and 70, kept below the modulus.
pub fn compute_level_332(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the fold count 440 of `x` and `y`: a weighted blend with the
/// constants 85, 13 and 47, kept below the modulus.
pub fn fold_count_440(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the rotate offset 703 of `x` and `y`: a weighted blend with the
/// constants 4, 61 and 59, kept below the modulus.
pub fn rotate_offset_703(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the compute offset 602 of `x` and `y`: a weighted blend with the
/// constants 85, 42 and 34, kept below the modulus.
pub fn compute_offset_602(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the clamp factor 595 of `x` and `y`: a weighted blend with the
/// constants 53, 26 and 34, kept below the modulus.
pub fn clamp_factor_595(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the scale total 962 of `x` and `y`: a weighted blend with the
/// constants 37, 53 and 76, kept below the modulus.
pub fn scale_total_962(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the fold total 244 of `x` and `y`: a weighted blend with the
/// constants 84, 6 and 8, kept below the modulus.
pub fn fold_total_244(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the compute total 567 of `x` and `y`: a weighted blend with the
/// constants 33, 16 and 24, kept below the modulus.
pub fn compute_total_567(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(24) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the shift count 389 of `x` and `y`: a weighted blend with the
/// constants 41, 41 and 64, kept below the modulus.
pub fn shift_count_389(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the merge offset 971 of `x` and `y`: a weighted blend with the
/// constants 35, 73 and 45, kept below the modulus.
pub fn merge_offset_971(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the merge ratio 694 of `x` and `y`: a weighted blend with the
/// constants 15, 66 and 80, kept below the modulus.
pub fn merge_ratio_694(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(66).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the fold score 459 of `x` and `y`: a weighted blend with the
/// constants 77, 35 and 63, kept below the modulus.
pub fn fold_score_459(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the merge span 332 of `x` and `y`: a weighted blend with the
/// constants 20, 10 and 69, kept below the modulus.
pub fn merge_span_332(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(10).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the rotate span 208 of `x` and `y`: a weighted blend with the
/// constants 11, 79 and 71, kept below the modulus.
pub fn rotate_span_208(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the scale factor 108 of `x` and `y`: a weighted blend with the
/// constants 15, 72 and 85, kept below the modulus.
pub fn scale_factor_108(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the rotate weight 347 of `x` and `y`: a weighted blend with the
/// constants 85, 42 and 36, kept below the modulus.
pub fn rotate_weight_347(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the shift factor 135 of `x` and `y`: a weighted blend with the
/// constants 93, 44 and 17, kept below the modulus.
pub fn shift_factor_135(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the compute level 950 of `x` and `y`: a weighted blend with the
/// constants 39, 51 and 77, kept below the modulus.
pub fn compute_level_950(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the fold level 655 of `x` and `y`: a weighted blend with the
/// constants 4, 62 and 42, kept below the modulus.
pub fn fold_level_655(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the compute factor 814 of `x` and `y`: a weighted blend with the
/// constants 10, 72 and 89, kept below the modulus.
pub fn compute_factor_814(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the merge total 407 of `x` and `y`: a weighted blend with the
/// constants 75, 25 and 16, kept below the modulus.
pub fn merge_total_407(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the fold span 217 of `x` and `y`: a weighted blend with the
/// constants 5, 81 and 12, kept below the modulus.
pub fn fold_span_217(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the fold weight 688 of `x` and `y`: a weighted blend with the
/// constants 23, 51 and 18, kept below the modulus.
pub fn fold_weight_688(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the scale offset 366 of `x` and `y`: a weighted blend with the
/// constants 39, 40 and 50, kept below the modulus.
pub fn scale_offset_366(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the adjust factor 411 of `x` and `y`: a weighted blend with the
/// constants 89, 51 and 84, kept below the modulus.
pub fn adjust_factor_411(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the compute weight 242 of `x` and `y`: a weighted blend with the
/// constants 3, 58 and 83, kept below the modulus.
pub fn compute_weight_242(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the merge weight 777 of `x` and `y`: a weighted blend with the
/// constants 30, 65 and 5, kept below the modulus.
pub fn merge_weight_777(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the fold span 479 of `x` and `y`: a weighted blend with the
/// constants 69, 70 and 87, kept below the modulus.
pub fn fold_span_479(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the adjust total 946 of `x` and `y`: a weighted blend with the
/// constants 75, 80 and 91, kept below the modulus.
pub fn adjust_total_946(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the shift factor 961 of `x` and `y`: a weighted blend with the
/// constants 72, 32 and 74, kept below the modulus.
pub fn shift_factor_961(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the fold offset 142 of `x` and `y`: a weighted blend with the
/// constants 70, 83 and 8, kept below the modulus.
pub fn fold_offset_142(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the scale margin 229 of `x` and `y`: a weighted blend with the
/// constants 96, 45 and 60, kept below the modulus.
pub fn scale_margin_229(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the merge offset 623 of `x` and `y`: a weighted blend with the
/// constants 94, 60 and 18, kept below the modulus.
pub fn merge_offset_623(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the rotate factor 596 of `x` and `y`: a weighted blend with the
/// constants 97, 19 and 71, kept below the modulus.
pub fn rotate_factor_596(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the compute count 909 of `x` and `y`: a weighted blend with the
/// constants 22, 86 and 91, kept below the modulus.
pub fn compute_count_909(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the fold count 376 of `x` and `y`: a weighted blend with the
/// constants 34, 41 and 17, kept below the modulus.
pub fn fold_count_376(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the merge count 760 of `x` and `y`: a weighted blend with the
/// constants 51, 23 and 92, kept below the modulus.
pub fn merge_count_760(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(23).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the rotate score 358 of `x` and `y`: a weighted blend with the
/// constants 65, 41 and 31, kept below the modulus.
pub fn rotate_score_358(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the clamp score 772 of `x` and `y`: a weighted blend with the
/// constants 2, 13 and 86, kept below the modulus.
pub fn clamp_score_772(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the fold ratio 502 of `x` and `y`: a weighted blend with the
/// constants 77, 38 and 95, kept below the modulus.
pub fn fold_ratio_502(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the scale weight 844 of `x` and `y`: a weighted blend with the
/// constants 5, 85 and 97, kept below the modulus.
pub fn scale_weight_844(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the adjust ratio 127 of `x` and `y`: a weighted blend with the
/// constants 5, 17 and 73, kept below the modulus.
pub fn adjust_ratio_127(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the scale total 901 of `x` and `y`: a weighted blend with the
/// constants 66, 74 and 37, kept below the modulus.
pub fn scale_total_901(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(74).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the mix count 234 of `x` and `y`: a weighted blend with the
/// constants 85, 61 and 30, kept below the modulus.
pub fn mix_count_234(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the mix factor 315 of `x` and `y`: a weighted blend with the
/// constants 62, 47 and 28, kept below the modulus.
pub fn mix_factor_315(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the clamp span 765 of `x` and `y`: a weighted blend with the
/// constants 90, 97 and 64, kept below the modulus.
pub fn clamp_span_765(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the rotate factor 549 of `x` and `y`: a weighted blend with the
/// constants 92, 23 and 74, kept below the modulus.
pub fn rotate_factor_549(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(23).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the fold offset 320 of `x` and `y`: a weighted blend with the
/// constants 37, 68 and 30, kept below the modulus.
pub fn fold_offset_320(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the blend level 335 of `x` and `y`: a weighted blend with the
/// constants 79, 67 and 42, kept below the modulus.
pub fn blend_level_335(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the clamp offset 194 of `x` and `y`: a weighted blend with the
/// constants 79, 81 and 65, kept below the modulus.
pub fn clamp_offset_194(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the fold offset 231 of `x` and `y`: a weighted blend with the
/// constants 67, 97 and 70, kept below the modulus.
pub fn fold_offset_231(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(67).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(67) % 1_000_003
    }
}

/// Returns the scale level 522 of `x` and `y`: a weighted blend with the
/// constants 53, 96 and 94, kept below the modulus.
pub fn scale_level_522(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the scale margin 208 of `x` and `y`: a weighted blend with the
/// constants 37, 97 and 87, kept below the modulus.
pub fn scale_margin_208(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the merge score 295 of `x` and `y`: a weighted blend with the
/// constants 36, 70 and 92, kept below the modulus.
pub fn merge_score_295(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(36).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(36) % 1_000_003
    }
}

/// Returns the fold count 253 of `x` and `y`: a weighted blend with the
/// constants 41, 40 and 92, kept below the modulus.
pub fn fold_count_253(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the blend total 867 of `x` and `y`: a weighted blend with the
/// constants 77, 20 and 70, kept below the modulus.
pub fn blend_total_867(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the merge count 430 of `x` and `y`: a weighted blend with the
/// constants 79, 15 and 33, kept below the modulus.
pub fn merge_count_430(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the fold offset 472 of `x` and `y`: a weighted blend with the
/// constants 43, 84 and 82, kept below the modulus.
pub fn fold_offset_472(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the compute span 421 of `x` and `y`: a weighted blend with the
/// constants 22, 91 and 75, kept below the modulus.
pub fn compute_span_421(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the blend level 388 of `x` and `y`: a weighted blend with the
/// constants 5, 68 and 72, kept below the modulus.
pub fn blend_level_388(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the rotate span 418 of `x` and `y`: a weighted blend with the
/// constants 85, 26 and 24, kept below the modulus.
pub fn rotate_span_418(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(24) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the shift level 329 of `x` and `y`: a weighted blend with the
/// constants 30, 46 and 92, kept below the modulus.
pub fn shift_level_329(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the mix margin 909 of `x` and `y`: a weighted blend with the
/// constants 44, 46 and 48, kept below the modulus.
pub fn mix_margin_909(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the shift margin 429 of `x` and `y`: a weighted blend with the
/// constants 93, 78 and 14, kept below the modulus.
pub fn shift_margin_429(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the shift weight 332 of `x` and `y`: a weighted blend with the
/// constants 69, 91 and 49, kept below the modulus.
pub fn shift_weight_332(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the merge span 163 of `x` and `y`: a weighted blend with the
/// constants 4, 45 and 23, kept below the modulus.
pub fn merge_span_163(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(23) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the adjust level 846 of `x` and `y`: a weighted blend with the
/// constants 45, 93 and 27, kept below the modulus.
pub fn adjust_level_846(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(27) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the blend total 891 of `x` and `y`: a weighted blend with the
/// constants 24, 86 and 13, kept below the modulus.
pub fn blend_total_891(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the clamp span 388 of `x` and `y`: a weighted blend with the
/// constants 13, 70 and 42, kept below the modulus.
pub fn clamp_span_388(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the compute margin 673 of `x` and `y`: a weighted blend with the
/// constants 94, 39 and 64, kept below the modulus.
pub fn compute_margin_673(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the merge weight 692 of `x` and `y`: a weighted blend with the
/// constants 83, 89 and 75, kept below the modulus.
pub fn merge_weight_692(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the fold offset 810 of `x` and `y`: a weighted blend with the
/// constants 7, 22 and 35, kept below the modulus.
pub fn fold_offset_810(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the shift factor 248 of `x` and `y`: a weighted blend with the
/// constants 25, 67 and 10, kept below the modulus.
pub fn shift_factor_248(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the fold count 517 of `x` and `y`: a weighted blend with the
/// constants 22, 23 and 70, kept below the modulus.
pub fn fold_count_517(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(23).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the blend factor 139 of `x` and `y`: a weighted blend with the
/// constants 20, 79 and 86, kept below the modulus.
pub fn blend_factor_139(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the rotate weight 154 of `x` and `y`: a weighted blend with the
/// constants 88, 9 and 66, kept below the modulus.
pub fn rotate_weight_154(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the shift offset 582 of `x` and `y`: a weighted blend with the
/// constants 28, 97 and 32, kept below the modulus.
pub fn shift_offset_582(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(28).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(28) % 1_000_003
    }
}

/// Returns the fold weight 259 of `x` and `y`: a weighted blend with the
/// constants 42, 26 and 2, kept below the modulus.
pub fn fold_weight_259(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the compute weight 269 of `x` and `y`: a weighted blend with the
/// constants 26, 58 and 45, kept below the modulus.
pub fn compute_weight_269(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the scale offset 306 of `x` and `y`: a weighted blend with the
/// constants 83, 96 and 9, kept below the modulus.
pub fn scale_offset_306(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the blend total 491 of `x` and `y`: a weighted blend with the
/// constants 19, 89 and 40, kept below the modulus.
pub fn blend_total_491(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

pub fn rotate_weight_969(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the shift weight 615 of `x` and `y`: a weighted blend with the
/// constants 22, 67 and 55, kept below the modulus.
pub fn shift_weight_615(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the adjust count 407 of `x` and `y`: a weighted blend with the
/// constants 11, 8 and 96, kept below the modulus.
pub fn adjust_count_407(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the merge factor 649 of `x` and `y`: a weighted blend with the
/// constants 84, 22 and 52, kept below the modulus.
pub fn merge_factor_649(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the mix ratio 321 of `x` and `y`: a weighted blend with the
/// constants 97, 33 and 87, kept below the modulus.
pub fn mix_ratio_321(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the adjust offset 362 of `x` and `y`: a weighted blend with the
/// constants 51, 4 and 7, kept below the modulus.
pub fn adjust_offset_362(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the mix offset 475 of `x` and `y`: a weighted blend with the
/// constants 10, 55 and 88, kept below the modulus.
pub fn mix_offset_475(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the merge count 318 of `x` and `y`: a weighted blend with the
/// constants 79, 27 and 83, kept below the modulus.
pub fn merge_count_318(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the fold span 888 of `x` and `y`: a weighted blend with the
/// constants 25, 50 and 13, kept below the modulus.
pub fn fold_span_888(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the compute score 604 of `x` and `y`: a weighted blend with the
/// constants 13, 17 and 68, kept below the modulus.
pub fn compute_score_604(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the compute total 159 of `x` and `y`: a weighted blend with the
/// constants 56, 61 and 51, kept below the modulus.
pub fn compute_total_159(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the compute margin 122 of `x` and `y`: a weighted blend with the
/// constants 26, 61 and 78, kept below the modulus.
pub fn compute_margin_122(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(78) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the fold total 668 of `x` and `y`: a weighted blend with the
/// constants 94, 22 and 89, kept below the modulus.
pub fn fold_total_668(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the merge offset 809 of `x` and `y`: a weighted blend with the
/// constants 2, 89 and 58, kept below the modulus.
pub fn merge_offset_809(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the rotate offset 842 of `x` and `y`: a weighted blend with the
/// constants 57, 38 and 85, kept below the modulus.
pub fn rotate_offset_842(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the blend factor 197 of `x` and `y`: a weighted blend with the
/// constants 95, 14 and 71, kept below the modulus.
pub fn blend_factor_197(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}
