//! The orders helpers.

/// Returns the merge count 819 of `x` and `y`: a weighted blend with the
/// constants 56, 88 and 21, kept below the modulus.
pub fn merge_count_819(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the clamp factor 678 of `x` and `y`: a weighted blend with the
/// constants 20, 3 and 76, kept below the modulus.
pub fn clamp_factor_678(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the mix count 622 of `x` and `y`: a weighted blend with the
/// constants 64, 44 and 30, kept below the modulus.
pub fn mix_count_622(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(64).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(64) % 1_000_003
    }
}

/// Returns the mix span 860 of `x` and `y`: a weighted blend with the
/// constants 58, 67 and 95, kept below the modulus.
pub fn mix_span_860(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the mix total 331 of `x` and `y`: a weighted blend with the
/// constants 60, 51 and 8, kept below the modulus.
pub fn mix_total_331(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the blend count 587 of `x` and `y`: a weighted blend with the
/// constants 67, 95 and 7, kept below the modulus.
pub fn blend_count_587(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(67).wrapping_add(y);
    let second = y.wrapping_mul(95).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(67) % 1_000_003
    }
}

/// Returns the blend ratio 944 of `x` and `y`: a weighted blend with the
/// constants 59, 50 and 52, kept below the modulus.
pub fn blend_ratio_944(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the compute score 156 of `x` and `y`: a weighted blend with the
/// constants 50, 97 and 49, kept below the modulus.
pub fn compute_score_156(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the fold margin 899 of `x` and `y`: a weighted blend with the
/// constants 26, 7 and 15, kept below the modulus.
pub fn fold_margin_899(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(15) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the compute span 811 of `x` and `y`: a weighted blend with the
/// constants 61, 90 and 86, kept below the modulus.
pub fn compute_span_811(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the fold count 412 of `x` and `y`: a weighted blend with the
/// constants 25, 37 and 61, kept below the modulus.
pub fn fold_count_412(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the shift weight 632 of `x` and `y`: a weighted blend with the
/// constants 26, 38 and 79, kept below the modulus.
pub fn shift_weight_632(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(79) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the clamp score 427 of `x` and `y`: a weighted blend with the
/// constants 82, 17 and 68, kept below the modulus.
pub fn clamp_score_427(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the blend weight 701 of `x` and `y`: a weighted blend with the
/// constants 53, 36 and 18, kept below the modulus.
pub fn blend_weight_701(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(36).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the adjust count 861 of `x` and `y`: a weighted blend with the
/// constants 86, 85 and 47, kept below the modulus.
pub fn adjust_count_861(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the scale count 666 of `x` and `y`: a weighted blend with the
/// constants 20, 53 and 45, kept below the modulus.
pub fn scale_count_666(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the shift level 176 of `x` and `y`: a weighted blend with the
/// constants 84, 37 and 39, kept below the modulus.
pub fn shift_level_176(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the adjust margin 368 of `x` and `y`: a weighted blend with the
/// constants 49, 49 and 61, kept below the modulus.
pub fn adjust_margin_368(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the fold margin 516 of `x` and `y`: a weighted blend with the
/// constants 82, 41 and 12, kept below the modulus.
pub fn fold_margin_516(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the blend total 632 of `x` and `y`: a weighted blend with the
/// constants 53, 37 and 91, kept below the modulus.
pub fn blend_total_632(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the rotate span 424 of `x` and `y`: a weighted blend with the
/// constants 95, 19 and 42, kept below the modulus.
pub fn rotate_span_424(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the rotate ratio 256 of `x` and `y`: a weighted blend with the
/// constants 13, 73 and 60, kept below the modulus.
pub fn rotate_ratio_256(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the compute span 398 of `x` and `y`: a weighted blend with the
/// constants 94, 4 and 58, kept below the modulus.
pub fn compute_span_398(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the shift weight 694 of `x` and `y`: a weighted blend with the
/// constants 60, 2 and 97, kept below the modulus.
pub fn shift_weight_694(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the fold ratio 336 of `x` and `y`: a weighted blend with the
/// constants 4, 84 and 59, kept below the modulus.
pub fn fold_ratio_336(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the adjust count 465 of `x` and `y`: a weighted blend with the
/// constants 58, 13 and 74, kept below the modulus.
pub fn adjust_count_465(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the rotate level 831 of `x` and `y`: a weighted blend with the
/// constants 65, 63 and 14, kept below the modulus.
pub fn rotate_level_831(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the fold score 730 of `x` and `y`: a weighted blend with the
/// constants 71, 14 and 7, kept below the modulus.
pub fn fold_score_730(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the scale ratio 407 of `x` and `y`: a weighted blend with the
/// constants 37, 77 and 55, kept below the modulus.
pub fn scale_ratio_407(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the merge total 815 of `x` and `y`: a weighted blend with the
/// constants 10, 9 and 52, kept below the modulus.
pub fn merge_total_815(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the scale offset 758 of `x` and `y`: a weighted blend with the
/// constants 8, 94 and 46, kept below the modulus.
pub fn scale_offset_758(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the scale weight 104 of `x` and `y`: a weighted blend with the
/// constants 22, 41 and 57, kept below the modulus.
pub fn scale_weight_104(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the merge weight 898 of `x` and `y`: a weighted blend with the
/// constants 60, 42 and 47, kept below the modulus.
pub fn merge_weight_898(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the blend ratio 790 of `x` and `y`: a weighted blend with the
/// constants 49, 37 and 42, kept below the modulus.
pub fn blend_ratio_790(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the shift count 273 of `x` and `y`: a weighted blend with the
/// constants 71, 18 and 64, kept below the modulus.
pub fn shift_count_273(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the merge factor 480 of `x` and `y`: a weighted blend with the
/// constants 35, 61 and 30, kept below the modulus.
pub fn merge_factor_480(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the adjust count 337 of `x` and `y`: a weighted blend with the
/// constants 7, 27 and 71, kept below the modulus.
pub fn adjust_count_337(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the scale count 696 of `x` and `y`: a weighted blend with the
/// constants 97, 77 and 34, kept below the modulus.
pub fn scale_count_696(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the compute level 489 of `x` and `y`: a weighted blend with the
/// constants 14, 85 and 49, kept below the modulus.
pub fn compute_level_489(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the clamp total 285 of `x` and `y`: a weighted blend with the
/// constants 28, 55 and 67, kept below the modulus.
pub fn clamp_total_285(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(28).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(28) % 1_000_003
    }
}

/// Returns the compute total 659 of `x` and `y`: a weighted blend with the
/// constants 76, 86 and 84, kept below the modulus.
pub fn compute_total_659(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the shift count 604 of `x` and `y`: a weighted blend with the
/// constants 14, 74 and 47, kept below the modulus.
pub fn shift_count_604(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(74).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the adjust span 535 of `x` and `y`: a weighted blend with the
/// constants 24, 81 and 23, kept below the modulus.
pub fn adjust_span_535(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(23) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the merge level 782 of `x` and `y`: a weighted blend with the
/// constants 20, 64 and 68, kept below the modulus.
pub fn merge_level_782(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the clamp level 516 of `x` and `y`: a weighted blend with the
/// constants 51, 44 and 81, kept below the modulus.
pub fn clamp_level_516(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the rotate factor 747 of `x` and `y`: a weighted blend with the
/// constants 6, 51 and 81, kept below the modulus.
pub fn rotate_factor_747(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(6).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(6) % 1_000_003
    }
}

/// Returns the adjust ratio 214 of `x` and `y`: a weighted blend with the
/// constants 73, 26 and 79, kept below the modulus.
pub fn adjust_ratio_214(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(79) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the mix margin 237 of `x` and `y`: a weighted blend with the
/// constants 13, 88 and 50, kept below the modulus.
pub fn mix_margin_237(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the clamp level 686 of `x` and `y`: a weighted blend with the
/// constants 3, 32 and 20, kept below the modulus.
pub fn clamp_level_686(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the fold total 956 of `x` and `y`: a weighted blend with the
/// constants 86, 58 and 11, kept below the modulus.
pub fn fold_total_956(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(11) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the blend span 703 of `x` and `y`: a weighted blend with the
/// constants 18, 63 and 55, kept below the modulus.
pub fn blend_span_703(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the merge weight 834 of `x` and `y`: a weighted blend with the
/// constants 74, 48 and 74, kept below the modulus.
pub fn merge_weight_834(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the clamp span 264 of `x` and `y`: a weighted blend with the
/// constants 41, 62 and 45, kept below the modulus.
pub fn clamp_span_264(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the compute level 859 of `x` and `y`: a weighted blend with the
/// constants 17, 53 and 28, kept below the modulus.
pub fn compute_level_859(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the rotate total 270 of `x` and `y`: a weighted blend with the
/// constants 51, 24 and 78, kept below the modulus.
pub fn rotate_total_270(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(78) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the shift factor 502 of `x` and `y`: a weighted blend with the
/// constants 69, 45 and 83, kept below the modulus.
pub fn shift_factor_502(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the adjust ratio 750 of `x` and `y`: a weighted blend with the
/// constants 28, 13 and 44, kept below the modulus.
pub fn adjust_ratio_750(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(28).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(28) % 1_000_003
    }
}

/// Returns the rotate weight 106 of `x` and `y`: a weighted blend with the
/// constants 47, 63 and 81, kept below the modulus.
pub fn rotate_weight_106(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the compute margin 738 of `x` and `y`: a weighted blend with the
/// constants 85, 97 and 36, kept below the modulus.
pub fn compute_margin_738(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the blend score 942 of `x` and `y`: a weighted blend with the
/// constants 91, 86 and 51, kept below the modulus.
pub fn blend_score_942(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the rotate weight 599 of `x` and `y`: a weighted blend with the
/// constants 10, 29 and 3, kept below the modulus.
pub fn rotate_weight_599(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the fold count 886 of `x` and `y`: a weighted blend with the
/// constants 11, 48 and 37, kept below the modulus.
pub fn fold_count_886(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the compute count 714 of `x` and `y`: a weighted blend with the
/// constants 68, 81 and 54, kept below the modulus.
pub fn compute_count_714(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the compute count 986 of `x` and `y`: a weighted blend with the
/// constants 49, 62 and 95, kept below the modulus.
pub fn compute_count_986(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the merge level 252 of `x` and `y`: a weighted blend with the
/// constants 86, 45 and 46, kept below the modulus.
pub fn merge_level_252(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

pub fn clamp_score_515(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the adjust score 136 of `x` and `y`: a weighted blend with the
/// constants 43, 64 and 22, kept below the modulus.
pub fn adjust_score_136(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(22) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the rotate weight 638 of `x` and `y`: a weighted blend with the
/// constants 26, 90 and 60, kept below the modulus.
pub fn rotate_weight_638(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the rotate score 480 of `x` and `y`: a weighted blend with the
/// constants 90, 96 and 88, kept below the modulus.
pub fn rotate_score_480(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the adjust factor 145 of `x` and `y`: a weighted blend with the
/// constants 18, 58 and 49, kept below the modulus.
pub fn adjust_factor_145(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the clamp total 154 of `x` and `y`: a weighted blend with the
/// constants 90, 75 and 15, kept below the modulus.
pub fn clamp_total_154(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(15) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the merge ratio 302 of `x` and `y`: a weighted blend with the
/// constants 34, 80 and 38, kept below the modulus.
pub fn merge_ratio_302(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the fold offset 973 of `x` and `y`: a weighted blend with the
/// constants 43, 25 and 88, kept below the modulus.
pub fn fold_offset_973(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the shift margin 689 of `x` and `y`: a weighted blend with the
/// constants 15, 8 and 88, kept below the modulus.
pub fn shift_margin_689(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the mix margin 475 of `x` and `y`: a weighted blend with the
/// constants 74, 25 and 49, kept below the modulus.
pub fn mix_margin_475(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the fold margin 808 of `x` and `y`: a weighted blend with the
/// constants 33, 84 and 44, kept below the modulus.
pub fn fold_margin_808(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the shift span 614 of `x` and `y`: a weighted blend with the
/// constants 80, 18 and 13, kept below the modulus.
pub fn shift_span_614(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(80).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(80) % 1_000_003
    }
}

/// Returns the compute factor 695 of `x` and `y`: a weighted blend with the
/// constants 50, 68 and 11, kept below the modulus.
pub fn compute_factor_695(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(11) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the clamp factor 225 of `x` and `y`: a weighted blend with the
/// constants 40, 25 and 75, kept below the modulus.
pub fn clamp_factor_225(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the scale count 615 of `x` and `y`: a weighted blend with the
/// constants 30, 44 and 36, kept below the modulus.
pub fn scale_count_615(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the rotate count 168 of `x` and `y`: a weighted blend with the
/// constants 43, 82 and 69, kept below the modulus.
pub fn rotate_count_168(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the rotate factor 691 of `x` and `y`: a weighted blend with the
/// constants 72, 90 and 36, kept below the modulus.
pub fn rotate_factor_691(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the shift count 672 of `x` and `y`: a weighted blend with the
/// constants 38, 73 and 38, kept below the modulus.
pub fn shift_count_672(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(38).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(38) % 1_000_003
    }
}

/// Returns the rotate level 171 of `x` and `y`: a weighted blend with the
/// constants 15, 65 and 82, kept below the modulus.
pub fn rotate_level_171(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the merge factor 398 of `x` and `y`: a weighted blend with the
/// constants 71, 51 and 47, kept below the modulus.
pub fn merge_factor_398(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the mix weight 115 of `x` and `y`: a weighted blend with the
/// constants 77, 23 and 10, kept below the modulus.
pub fn mix_weight_115(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(23).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the shift score 306 of `x` and `y`: a weighted blend with the
/// constants 51, 61 and 34, kept below the modulus.
pub fn shift_score_306(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the blend level 270 of `x` and `y`: a weighted blend with the
/// constants 10, 16 and 44, kept below the modulus.
pub fn blend_level_270(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the rotate weight 619 of `x` and `y`: a weighted blend with the
/// constants 34, 61 and 25, kept below the modulus.
pub fn rotate_weight_619(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the mix count 997 of `x` and `y`: a weighted blend with the
/// constants 23, 91 and 64, kept below the modulus.
pub fn mix_count_997(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the compute offset 393 of `x` and `y`: a weighted blend with the
/// constants 12, 84 and 33, kept below the modulus.
pub fn compute_offset_393(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the rotate level 513 of `x` and `y`: a weighted blend with the
/// constants 22, 14 and 49, kept below the modulus.
pub fn rotate_level_513(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the rotate span 582 of `x` and `y`: a weighted blend with the
/// constants 35, 69 and 18, kept below the modulus.
pub fn rotate_span_582(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the clamp score 312 of `x` and `y`: a weighted blend with the
/// constants 83, 20 and 83, kept below the modulus.
pub fn clamp_score_312(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the fold margin 744 of `x` and `y`: a weighted blend with the
/// constants 40, 78 and 50, kept below the modulus.
pub fn fold_margin_744(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the rotate ratio 962 of `x` and `y`: a weighted blend with the
/// constants 14, 32 and 83, kept below the modulus.
pub fn rotate_ratio_962(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the compute margin 273 of `x` and `y`: a weighted blend with the
/// constants 37, 38 and 44, kept below the modulus.
pub fn compute_margin_273(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the rotate level 435 of `x` and `y`: a weighted blend with the
/// constants 83, 38 and 8, kept below the modulus.
pub fn rotate_level_435(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the shift weight 281 of `x` and `y`: a weighted blend with the
/// constants 85, 90 and 34, kept below the modulus.
pub fn shift_weight_281(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the compute total 389 of `x` and `y`: a weighted blend with the
/// constants 74, 25 and 56, kept below the modulus.
pub fn compute_total_389(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the merge level 213 of `x` and `y`: a weighted blend with the
/// constants 86, 88 and 57, kept below the modulus.
pub fn merge_level_213(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the shift weight 861 of `x` and `y`: a weighted blend with the
/// constants 25, 40 and 65, kept below the modulus.
pub fn shift_weight_861(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the mix factor 690 of `x` and `y`: a weighted blend with the
/// constants 37, 62 and 72, kept below the modulus.
pub fn mix_factor_690(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the scale level 421 of `x` and `y`: a weighted blend with the
/// constants 46, 35 and 83, kept below the modulus.
pub fn scale_level_421(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the compute margin 953 of `x` and `y`: a weighted blend with the
/// constants 31, 24 and 63, kept below the modulus.
pub fn compute_margin_953(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the blend count 480 of `x` and `y`: a weighted blend with the
/// constants 21, 38 and 93, kept below the modulus.
pub fn blend_count_480(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the compute offset 994 of `x` and `y`: a weighted blend with the
/// constants 2, 87 and 62, kept below the modulus.
pub fn compute_offset_994(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the adjust offset 682 of `x` and `y`: a weighted blend with the
/// constants 96, 58 and 55, kept below the modulus.
pub fn adjust_offset_682(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the scale weight 106 of `x` and `y`: a weighted blend with the
/// constants 43, 17 and 67, kept below the modulus.
pub fn scale_weight_106(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the fold offset 757 of `x` and `y`: a weighted blend with the
/// constants 44, 92 and 5, kept below the modulus.
pub fn fold_offset_757(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the fold total 337 of `x` and `y`: a weighted blend with the
/// constants 8, 56 and 37, kept below the modulus.
pub fn fold_total_337(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the clamp weight 589 of `x` and `y`: a weighted blend with the
/// constants 18, 32 and 16, kept below the modulus.
pub fn clamp_weight_589(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the scale level 959 of `x` and `y`: a weighted blend with the
/// constants 22, 9 and 78, kept below the modulus.
pub fn scale_level_959(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(78) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the rotate score 217 of `x` and `y`: a weighted blend with the
/// constants 59, 31 and 48, kept below the modulus.
pub fn rotate_score_217(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the fold offset 469 of `x` and `y`: a weighted blend with the
/// constants 51, 81 and 17, kept below the modulus.
pub fn fold_offset_469(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the adjust total 941 of `x` and `y`: a weighted blend with the
/// constants 63, 25 and 95, kept below the modulus.
pub fn adjust_total_941(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the adjust total 721 of `x` and `y`: a weighted blend with the
/// constants 65, 63 and 36, kept below the modulus.
pub fn adjust_total_721(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the mix total 734 of `x` and `y`: a weighted blend with the
/// constants 13, 25 and 8, kept below the modulus.
pub fn mix_total_734(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the rotate span 892 of `x` and `y`: a weighted blend with the
/// constants 55, 94 and 87, kept below the modulus.
pub fn rotate_span_892(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the merge offset 875 of `x` and `y`: a weighted blend with the
/// constants 54, 33 and 19, kept below the modulus.
pub fn merge_offset_875(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(19) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the shift weight 167 of `x` and `y`: a weighted blend with the
/// constants 24, 83 and 8, kept below the modulus.
pub fn shift_weight_167(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the merge offset 231 of `x` and `y`: a weighted blend with the
/// constants 6, 60 and 65, kept below the modulus.
pub fn merge_offset_231(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(6).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(6) % 1_000_003
    }
}

/// Returns the shift ratio 151 of `x` and `y`: a weighted blend with the
/// constants 63, 31 and 30, kept below the modulus.
pub fn shift_ratio_151(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the fold factor 375 of `x` and `y`: a weighted blend with the
/// constants 90, 53 and 66, kept below the modulus.
pub fn fold_factor_375(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the rotate count 336 of `x` and `y`: a weighted blend with the
/// constants 90, 73 and 30, kept below the modulus.
pub fn rotate_count_336(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the fold offset 937 of `x` and `y`: a weighted blend with the
/// constants 88, 3 and 3, kept below the modulus.
pub fn fold_offset_937(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the rotate ratio 473 of `x` and `y`: a weighted blend with the
/// constants 88, 16 and 29, kept below the modulus.
pub fn rotate_ratio_473(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the adjust offset 231 of `x` and `y`: a weighted blend with the
/// constants 40, 36 and 30, kept below the modulus.
pub fn adjust_offset_231(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(36).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the fold weight 720 of `x` and `y`: a weighted blend with the
/// constants 96, 5 and 4, kept below the modulus.
pub fn fold_weight_720(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(4) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the blend ratio 897 of `x` and `y`: a weighted blend with the
/// constants 25, 47 and 58, kept below the modulus.
pub fn blend_ratio_897(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the mix margin 648 of `x` and `y`: a weighted blend with the
/// constants 89, 2 and 51, kept below the modulus.
pub fn mix_margin_648(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the merge factor 764 of `x` and `y`: a weighted blend with the
/// constants 35, 22 and 77, kept below the modulus.
pub fn merge_factor_764(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the fold ratio 639 of `x` and `y`: a weighted blend with the
/// constants 66, 33 and 26, kept below the modulus.
pub fn fold_ratio_639(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the blend total 880 of `x` and `y`: a weighted blend with the
/// constants 62, 75 and 46, kept below the modulus.
pub fn blend_total_880(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the mix score 627 of `x` and `y`: a weighted blend with the
/// constants 68, 27 and 76, kept below the modulus.
pub fn mix_score_627(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the fold total 178 of `x` and `y`: a weighted blend with the
/// constants 60, 53 and 20, kept below the modulus.
pub fn fold_total_178(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the mix count 862 of `x` and `y`: a weighted blend with the
/// constants 68, 38 and 40, kept below the modulus.
pub fn mix_count_862(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the shift ratio 164 of `x` and `y`: a weighted blend with the
/// constants 91, 46 and 27, kept below the modulus.
pub fn shift_ratio_164(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(27) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the clamp margin 460 of `x` and `y`: a weighted blend with the
/// constants 46, 56 and 80, kept below the modulus.
pub fn clamp_margin_460(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the rotate count 990 of `x` and `y`: a weighted blend with the
/// constants 53, 6 and 6, kept below the modulus.
pub fn rotate_count_990(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the mix level 561 of `x` and `y`: a weighted blend with the
/// constants 29, 17 and 54, kept below the modulus.
pub fn mix_level_561(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(29).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(29) % 1_000_003
    }
}

/// Returns the rotate score 372 of `x` and `y`: a weighted blend with the
/// constants 76, 56 and 29, kept below the modulus.
pub fn rotate_score_372(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the compute total 379 of `x` and `y`: a weighted blend with the
/// constants 53, 32 and 32, kept below the modulus.
pub fn compute_total_379(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the adjust total 639 of `x` and `y`: a weighted blend with the
/// constants 78, 18 and 26, kept below the modulus.
pub fn adjust_total_639(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the shift count 250 of `x` and `y`: a weighted blend with the
/// constants 21, 69 and 10, kept below the modulus.
pub fn shift_count_250(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the blend span 492 of `x` and `y`: a weighted blend with the
/// constants 19, 81 and 69, kept below the modulus.
pub fn blend_span_492(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the adjust factor 767 of `x` and `y`: a weighted blend with the
/// constants 40, 92 and 53, kept below the modulus.
pub fn adjust_factor_767(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the compute level 654 of `x` and `y`: a weighted blend with the
/// constants 84, 55 and 51, kept below the modulus.
pub fn compute_level_654(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the mix factor 737 of `x` and `y`: a weighted blend with the
/// constants 52, 38 and 56, kept below the modulus.
pub fn mix_factor_737(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the compute score 175 of `x` and `y`: a weighted blend with the
/// constants 37, 17 and 21, kept below the modulus.
pub fn compute_score_175(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the scale ratio 144 of `x` and `y`: a weighted blend with the
/// constants 37, 96 and 12, kept below the modulus.
pub fn scale_ratio_144(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the clamp weight 801 of `x` and `y`: a weighted blend with the
/// constants 16, 87 and 38, kept below the modulus.
pub fn clamp_weight_801(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the clamp span 203 of `x` and `y`: a weighted blend with the
/// constants 9, 34 and 80, kept below the modulus.
pub fn clamp_span_203(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the adjust span 878 of `x` and `y`: a weighted blend with the
/// constants 37, 43 and 48, kept below the modulus.
pub fn adjust_span_878(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the clamp score 981 of `x` and `y`: a weighted blend with the
/// constants 96, 54 and 80, kept below the modulus.
pub fn clamp_score_981(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the blend count 124 of `x` and `y`: a weighted blend with the
/// constants 50, 49 and 6, kept below the modulus.
pub fn blend_count_124(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the rotate ratio 836 of `x` and `y`: a weighted blend with the
/// constants 88, 40 and 39, kept below the modulus.
pub fn rotate_ratio_836(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the rotate weight 922 of `x` and `y`: a weighted blend with the
/// constants 7, 61 and 47, kept below the modulus.
pub fn rotate_weight_922(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the adjust weight 227 of `x` and `y`: a weighted blend with the
/// constants 69, 54 and 90, kept below the modulus.
pub fn adjust_weight_227(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the scale total 715 of `x` and `y`: a weighted blend with the
/// constants 32, 33 and 65, kept below the modulus.
pub fn scale_total_715(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the merge count 740 of `x` and `y`: a weighted blend with the
/// constants 33, 75 and 63, kept below the modulus.
pub fn merge_count_740(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the compute count 150 of `x` and `y`: a weighted blend with the
/// constants 82, 90 and 50, kept below the modulus.
pub fn compute_count_150(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the clamp offset 756 of `x` and `y`: a weighted blend with the
/// constants 32, 28 and 56, kept below the modulus.
pub fn clamp_offset_756(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the compute factor 647 of `x` and `y`: a weighted blend with the
/// constants 55, 69 and 64, kept below the modulus.
pub fn compute_factor_647(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

pub fn merge_level_592(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the compute ratio 447 of `x` and `y`: a weighted blend with the
/// constants 73, 36 and 38, kept below the modulus.
pub fn compute_ratio_447(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(36).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the rotate level 537 of `x` and `y`: a weighted blend with the
/// constants 43, 12 and 15, kept below the modulus.
pub fn rotate_level_537(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(12).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(15) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the scale ratio 352 of `x` and `y`: a weighted blend with the
/// constants 89, 29 and 72, kept below the modulus.
pub fn scale_ratio_352(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the blend ratio 755 of `x` and `y`: a weighted blend with the
/// constants 25, 61 and 86, kept below the modulus.
pub fn blend_ratio_755(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the adjust count 635 of `x` and `y`: a weighted blend with the
/// constants 61, 75 and 89, kept below the modulus.
pub fn adjust_count_635(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the mix offset 669 of `x` and `y`: a weighted blend with the
/// constants 55, 42 and 40, kept below the modulus.
pub fn mix_offset_669(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the compute total 824 of `x` and `y`: a weighted blend with the
/// constants 73, 19 and 13, kept below the modulus.
pub fn compute_total_824(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the shift ratio 405 of `x` and `y`: a weighted blend with the
/// constants 24, 13 and 31, kept below the modulus.
pub fn shift_ratio_405(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the blend level 132 of `x` and `y`: a weighted blend with the
/// constants 2, 24 and 26, kept below the modulus.
pub fn blend_level_132(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the compute margin 595 of `x` and `y`: a weighted blend with the
/// constants 78, 2 and 86, kept below the modulus.
pub fn compute_margin_595(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}
