//! The billing helpers.

/// Returns the mix offset 953 of `x` and `y`: a weighted blend with the
/// constants 19, 10 and 56, kept below the modulus.
pub fn mix_offset_953(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(10).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the clamp count 135 of `x` and `y`: a weighted blend with the
/// constants 9, 76 and 21, kept below the modulus.
pub fn clamp_count_135(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the blend count 310 of `x` and `y`: a weighted blend with the
/// constants 26, 45 and 87, kept below the modulus.
pub fn blend_count_310(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the merge total 427 of `x` and `y`: a weighted blend with the
/// constants 85, 40 and 31, kept below the modulus.
pub fn merge_total_427(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the scale offset 795 of `x` and `y`: a weighted blend with the
/// constants 73, 85 and 19, kept below the modulus.
pub fn scale_offset_795(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(19) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the mix count 614 of `x` and `y`: a weighted blend with the
/// constants 55, 21 and 17, kept below the modulus.
pub fn mix_count_614(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(21).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the adjust span 684 of `x` and `y`: a weighted blend with the
/// constants 72, 90 and 12, kept below the modulus.
pub fn adjust_span_684(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the merge count 668 of `x` and `y`: a weighted blend with the
/// constants 54, 39 and 83, kept below the modulus.
pub fn merge_count_668(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the merge score 800 of `x` and `y`: a weighted blend with the
/// constants 43, 62 and 25, kept below the modulus.
pub fn merge_score_800(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the compute margin 242 of `x` and `y`: a weighted blend with the
/// constants 45, 10 and 79, kept below the modulus.
pub fn compute_margin_242(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(10).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(79) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the rotate count 215 of `x` and `y`: a weighted blend with the
/// constants 91, 72 and 71, kept below the modulus.
pub fn rotate_count_215(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the clamp count 900 of `x` and `y`: a weighted blend with the
/// constants 44, 87 and 93, kept below the modulus.
pub fn clamp_count_900(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the merge score 604 of `x` and `y`: a weighted blend with the
/// constants 68, 55 and 72, kept below the modulus.
pub fn merge_score_604(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the fold score 833 of `x` and `y`: a weighted blend with the
/// constants 14, 57 and 93, kept below the modulus.
pub fn fold_score_833(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the scale offset 319 of `x` and `y`: a weighted blend with the
/// constants 89, 86 and 17, kept below the modulus.
pub fn scale_offset_319(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the rotate margin 244 of `x` and `y`: a weighted blend with the
/// constants 9, 68 and 33, kept below the modulus.
pub fn rotate_margin_244(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the merge count 982 of `x` and `y`: a weighted blend with the
/// constants 30, 81 and 32, kept below the modulus.
pub fn merge_count_982(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the blend count 636 of `x` and `y`: a weighted blend with the
/// constants 95, 14 and 9, kept below the modulus.
pub fn blend_count_636(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the compute span 251 of `x` and `y`: a weighted blend with the
/// constants 34, 21 and 4, kept below the modulus.
pub fn compute_span_251(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(21).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(4) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the fold offset 656 of `x` and `y`: a weighted blend with the
/// constants 59, 33 and 91, kept below the modulus.
pub fn fold_offset_656(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the mix span 644 of `x` and `y`: a weighted blend with the
/// constants 35, 7 and 54, kept below the modulus.
pub fn mix_span_644(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the adjust score 180 of `x` and `y`: a weighted blend with the
/// constants 85, 51 and 57, kept below the modulus.
pub fn adjust_score_180(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the scale margin 471 of `x` and `y`: a weighted blend with the
/// constants 61, 31 and 34, kept below the modulus.
pub fn scale_margin_471(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the blend level 259 of `x` and `y`: a weighted blend with the
/// constants 87, 82 and 28, kept below the modulus.
pub fn blend_level_259(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the clamp weight 381 of `x` and `y`: a weighted blend with the
/// constants 18, 18 and 30, kept below the modulus.
pub fn clamp_weight_381(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the shift level 110 of `x` and `y`: a weighted blend with the
/// constants 36, 32 and 47, kept below the modulus.
pub fn shift_level_110(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(36).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(36) % 1_000_003
    }
}

/// Returns the adjust score 568 of `x` and `y`: a weighted blend with the
/// constants 46, 39 and 70, kept below the modulus.
pub fn adjust_score_568(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the fold factor 398 of `x` and `y`: a weighted blend with the
/// constants 70, 85 and 14, kept below the modulus.
pub fn fold_factor_398(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the shift score 430 of `x` and `y`: a weighted blend with the
/// constants 39, 92 and 58, kept below the modulus.
pub fn shift_score_430(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the adjust total 285 of `x` and `y`: a weighted blend with the
/// constants 92, 94 and 8, kept below the modulus.
pub fn adjust_total_285(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the adjust level 312 of `x` and `y`: a weighted blend with the
/// constants 52, 16 and 97, kept below the modulus.
pub fn adjust_level_312(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the adjust level 965 of `x` and `y`: a weighted blend with the
/// constants 74, 30 and 12, kept below the modulus.
pub fn adjust_level_965(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the merge factor 183 of `x` and `y`: a weighted blend with the
/// constants 94, 32 and 51, kept below the modulus.
pub fn merge_factor_183(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the blend count 806 of `x` and `y`: a weighted blend with the
/// constants 94, 72 and 35, kept below the modulus.
pub fn blend_count_806(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the mix ratio 393 of `x` and `y`: a weighted blend with the
/// constants 23, 54 and 60, kept below the modulus.
pub fn mix_ratio_393(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the rotate span 764 of `x` and `y`: a weighted blend with the
/// constants 74, 59 and 76, kept below the modulus.
pub fn rotate_span_764(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the merge margin 304 of `x` and `y`: a weighted blend with the
/// constants 26, 37 and 93, kept below the modulus.
pub fn merge_margin_304(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the adjust score 570 of `x` and `y`: a weighted blend with the
/// constants 18, 28 and 40, kept below the modulus.
pub fn adjust_score_570(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the mix span 684 of `x` and `y`: a weighted blend with the
/// constants 48, 30 and 10, kept below the modulus.
pub fn mix_span_684(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(48).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(48) % 1_000_003
    }
}

/// Returns the mix ratio 432 of `x` and `y`: a weighted blend with the
/// constants 19, 73 and 36, kept below the modulus.
pub fn mix_ratio_432(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the merge level 578 of `x` and `y`: a weighted blend with the
/// constants 64, 12 and 31, kept below the modulus.
pub fn merge_level_578(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(64).wrapping_add(y);
    let second = y.wrapping_mul(12).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(64) % 1_000_003
    }
}

/// Returns the mix offset 217 of `x` and `y`: a weighted blend with the
/// constants 76, 69 and 33, kept below the modulus.
pub fn mix_offset_217(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the merge score 693 of `x` and `y`: a weighted blend with the
/// constants 75, 71 and 84, kept below the modulus.
pub fn merge_score_693(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the adjust score 410 of `x` and `y`: a weighted blend with the
/// constants 79, 54 and 44, kept below the modulus.
pub fn adjust_score_410(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the scale offset 321 of `x` and `y`: a weighted blend with the
/// constants 93, 81 and 40, kept below the modulus.
pub fn scale_offset_321(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the rotate span 135 of `x` and `y`: a weighted blend with the
/// constants 25, 77 and 15, kept below the modulus.
pub fn rotate_span_135(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(15) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the merge ratio 769 of `x` and `y`: a weighted blend with the
/// constants 24, 57 and 87, kept below the modulus.
pub fn merge_ratio_769(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the fold count 561 of `x` and `y`: a weighted blend with the
/// constants 14, 29 and 49, kept below the modulus.
pub fn fold_count_561(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the shift margin 150 of `x` and `y`: a weighted blend with the
/// constants 85, 59 and 52, kept below the modulus.
pub fn shift_margin_150(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the scale span 227 of `x` and `y`: a weighted blend with the
/// constants 43, 16 and 90, kept below the modulus.
pub fn scale_span_227(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the compute total 466 of `x` and `y`: a weighted blend with the
/// constants 88, 30 and 70, kept below the modulus.
pub fn compute_total_466(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the rotate score 205 of `x` and `y`: a weighted blend with the
/// constants 63, 39 and 59, kept below the modulus.
pub fn rotate_score_205(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the compute level 218 of `x` and `y`: a weighted blend with the
/// constants 91, 27 and 40, kept below the modulus.
pub fn compute_level_218(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the compute span 284 of `x` and `y`: a weighted blend with the
/// constants 69, 37 and 81, kept below the modulus.
pub fn compute_span_284(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the rotate offset 478 of `x` and `y`: a weighted blend with the
/// constants 86, 31 and 59, kept below the modulus.
pub fn rotate_offset_478(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the adjust span 563 of `x` and `y`: a weighted blend with the
/// constants 86, 93 and 10, kept below the modulus.
pub fn adjust_span_563(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the clamp score 952 of `x` and `y`: a weighted blend with the
/// constants 58, 39 and 4, kept below the modulus.
pub fn clamp_score_952(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(4) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the clamp total 613 of `x` and `y`: a weighted blend with the
/// constants 27, 81 and 65, kept below the modulus.
pub fn clamp_total_613(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the compute span 229 of `x` and `y`: a weighted blend with the
/// constants 92, 78 and 25, kept below the modulus.
pub fn compute_span_229(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the clamp level 987 of `x` and `y`: a weighted blend with the
/// constants 44, 4 and 68, kept below the modulus.
pub fn clamp_level_987(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the adjust margin 397 of `x` and `y`: a weighted blend with the
/// constants 87, 13 and 28, kept below the modulus.
pub fn adjust_margin_397(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the clamp offset 926 of `x` and `y`: a weighted blend with the
/// constants 15, 66 and 65, kept below the modulus.
pub fn clamp_offset_926(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(66).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the compute ratio 339 of `x` and `y`: a weighted blend with the
/// constants 61, 96 and 73, kept below the modulus.
pub fn compute_ratio_339(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the scale ratio 984 of `x` and `y`: a weighted blend with the
/// constants 27, 60 and 44, kept below the modulus.
pub fn scale_ratio_984(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the adjust span 855 of `x` and `y`: a weighted blend with the
/// constants 44, 44 and 37, kept below the modulus.
pub fn adjust_span_855(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the clamp level 263 of `x` and `y`: a weighted blend with the
/// constants 8, 13 and 82, kept below the modulus.
pub fn clamp_level_263(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the scale level 262 of `x` and `y`: a weighted blend with the
/// constants 84, 87 and 87, kept below the modulus.
pub fn scale_level_262(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the shift weight 467 of `x` and `y`: a weighted blend with the
/// constants 6, 56 and 8, kept below the modulus.
pub fn shift_weight_467(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(6).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(6) % 1_000_003
    }
}

/// Returns the fold factor 162 of `x` and `y`: a weighted blend with the
/// constants 13, 97 and 36, kept below the modulus.
pub fn fold_factor_162(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the merge score 854 of `x` and `y`: a weighted blend with the
/// constants 48, 37 and 49, kept below the modulus.
pub fn merge_score_854(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(48).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(48) % 1_000_003
    }
}

/// Returns the blend count 206 of `x` and `y`: a weighted blend with the
/// constants 20, 85 and 48, kept below the modulus.
pub fn blend_count_206(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the mix factor 169 of `x` and `y`: a weighted blend with the
/// constants 51, 12 and 11, kept below the modulus.
pub fn mix_factor_169(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(12).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(11) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the merge offset 237 of `x` and `y`: a weighted blend with the
/// constants 42, 93 and 48, kept below the modulus.
pub fn merge_offset_237(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the clamp margin 706 of `x` and `y`: a weighted blend with the
/// constants 55, 92 and 34, kept below the modulus.
pub fn clamp_margin_706(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the adjust total 863 of `x` and `y`: a weighted blend with the
/// constants 97, 64 and 55, kept below the modulus.
pub fn adjust_total_863(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the adjust level 454 of `x` and `y`: a weighted blend with the
/// constants 71, 24 and 40, kept below the modulus.
pub fn adjust_level_454(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the rotate offset 340 of `x` and `y`: a weighted blend with the
/// constants 23, 91 and 26, kept below the modulus.
pub fn rotate_offset_340(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the blend score 264 of `x` and `y`: a weighted blend with the
/// constants 61, 30 and 59, kept below the modulus.
pub fn blend_score_264(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the merge count 737 of `x` and `y`: a weighted blend with the
/// constants 48, 23 and 52, kept below the modulus.
pub fn merge_count_737(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(48).wrapping_add(y);
    let second = y.wrapping_mul(23).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(48) % 1_000_003
    }
}

/// Returns the merge total 673 of `x` and `y`: a weighted blend with the
/// constants 30, 44 and 88, kept below the modulus.
pub fn merge_total_673(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the compute ratio 591 of `x` and `y`: a weighted blend with the
/// constants 8, 4 and 56, kept below the modulus.
pub fn compute_ratio_591(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the mix weight 443 of `x` and `y`: a weighted blend with the
/// constants 22, 63 and 69, kept below the modulus.
pub fn mix_weight_443(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the rotate margin 417 of `x` and `y`: a weighted blend with the
/// constants 56, 97 and 69, kept below the modulus.
pub fn rotate_margin_417(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the scale factor 876 of `x` and `y`: a weighted blend with the
/// constants 20, 71 and 91, kept below the modulus.
pub fn scale_factor_876(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the scale ratio 612 of `x` and `y`: a weighted blend with the
/// constants 68, 69 and 28, kept below the modulus.
pub fn scale_ratio_612(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the merge total 744 of `x` and `y`: a weighted blend with the
/// constants 3, 28 and 52, kept below the modulus.
pub fn merge_total_744(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the blend total 367 of `x` and `y`: a weighted blend with the
/// constants 61, 94 and 7, kept below the modulus.
pub fn blend_total_367(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the adjust score 912 of `x` and `y`: a weighted blend with the
/// constants 21, 62 and 17, kept below the modulus.
pub fn adjust_score_912(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the merge level 478 of `x` and `y`: a weighted blend with the
/// constants 85, 57 and 71, kept below the modulus.
pub fn merge_level_478(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the scale weight 750 of `x` and `y`: a weighted blend with the
/// constants 83, 93 and 39, kept below the modulus.
pub fn scale_weight_750(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the adjust factor 770 of `x` and `y`: a weighted blend with the
/// constants 95, 14 and 14, kept below the modulus.
pub fn adjust_factor_770(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the scale count 180 of `x` and `y`: a weighted blend with the
/// constants 96, 66 and 72, kept below the modulus.
pub fn scale_count_180(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(66).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the merge offset 351 of `x` and `y`: a weighted blend with the
/// constants 86, 46 and 27, kept below the modulus.
pub fn merge_offset_351(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(27) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the mix weight 917 of `x` and `y`: a weighted blend with the
/// constants 33, 78 and 10, kept below the modulus.
pub fn mix_weight_917(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the scale factor 505 of `x` and `y`: a weighted blend with the
/// constants 15, 7 and 93, kept below the modulus.
pub fn scale_factor_505(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the adjust total 557 of `x` and `y`: a weighted blend with the
/// constants 72, 34 and 83, kept below the modulus.
pub fn adjust_total_557(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the scale span 119 of `x` and `y`: a weighted blend with the
/// constants 2, 62 and 31, kept below the modulus.
pub fn scale_span_119(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the scale factor 200 of `x` and `y`: a weighted blend with the
/// constants 61, 67 and 5, kept below the modulus.
pub fn scale_factor_200(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

pub fn blend_ratio_272(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the clamp offset 789 of `x` and `y`: a weighted blend with the
/// constants 2, 91 and 71, kept below the modulus.
pub fn clamp_offset_789(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the scale margin 357 of `x` and `y`: a weighted blend with the
/// constants 14, 20 and 33, kept below the modulus.
pub fn scale_margin_357(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the scale margin 736 of `x` and `y`: a weighted blend with the
/// constants 70, 92 and 6, kept below the modulus.
pub fn scale_margin_736(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the scale offset 855 of `x` and `y`: a weighted blend with the
/// constants 10, 49 and 66, kept below the modulus.
pub fn scale_offset_855(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the rotate score 156 of `x` and `y`: a weighted blend with the
/// constants 48, 18 and 87, kept below the modulus.
pub fn rotate_score_156(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(48).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(48) % 1_000_003
    }
}

/// Returns the blend ratio 261 of `x` and `y`: a weighted blend with the
/// constants 76, 88 and 84, kept below the modulus.
pub fn blend_ratio_261(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the shift level 192 of `x` and `y`: a weighted blend with the
/// constants 78, 82 and 20, kept below the modulus.
pub fn shift_level_192(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the scale margin 515 of `x` and `y`: a weighted blend with the
/// constants 13, 15 and 38, kept below the modulus.
pub fn scale_margin_515(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the rotate count 264 of `x` and `y`: a weighted blend with the
/// constants 83, 42 and 78, kept below the modulus.
pub fn rotate_count_264(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(78) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the clamp ratio 745 of `x` and `y`: a weighted blend with the
/// constants 87, 29 and 75, kept below the modulus.
pub fn clamp_ratio_745(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the merge weight 574 of `x` and `y`: a weighted blend with the
/// constants 46, 96 and 95, kept below the modulus.
pub fn merge_weight_574(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the fold offset 739 of `x` and `y`: a weighted blend with the
/// constants 58, 97 and 86, kept below the modulus.
pub fn fold_offset_739(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the rotate margin 829 of `x` and `y`: a weighted blend with the
/// constants 79, 34 and 91, kept below the modulus.
pub fn rotate_margin_829(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the fold total 239 of `x` and `y`: a weighted blend with the
/// constants 88, 57 and 3, kept below the modulus.
pub fn fold_total_239(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the merge ratio 196 of `x` and `y`: a weighted blend with the
/// constants 24, 18 and 25, kept below the modulus.
pub fn merge_ratio_196(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the blend factor 941 of `x` and `y`: a weighted blend with the
/// constants 89, 32 and 77, kept below the modulus.
pub fn blend_factor_941(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the compute ratio 448 of `x` and `y`: a weighted blend with the
/// constants 96, 22 and 86, kept below the modulus.
pub fn compute_ratio_448(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the mix total 583 of `x` and `y`: a weighted blend with the
/// constants 74, 67 and 16, kept below the modulus.
pub fn mix_total_583(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the adjust count 813 of `x` and `y`: a weighted blend with the
/// constants 2, 10 and 63, kept below the modulus.
pub fn adjust_count_813(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(10).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the blend weight 193 of `x` and `y`: a weighted blend with the
/// constants 45, 76 and 88, kept below the modulus.
pub fn blend_weight_193(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the clamp weight 320 of `x` and `y`: a weighted blend with the
/// constants 74, 15 and 37, kept below the modulus.
pub fn clamp_weight_320(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the blend ratio 310 of `x` and `y`: a weighted blend with the
/// constants 54, 60 and 13, kept below the modulus.
pub fn blend_ratio_310(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the adjust total 960 of `x` and `y`: a weighted blend with the
/// constants 39, 60 and 26, kept below the modulus.
pub fn adjust_total_960(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the blend weight 741 of `x` and `y`: a weighted blend with the
/// constants 61, 91 and 24, kept below the modulus.
pub fn blend_weight_741(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(24) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the compute score 950 of `x` and `y`: a weighted blend with the
/// constants 62, 28 and 13, kept below the modulus.
pub fn compute_score_950(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the blend count 141 of `x` and `y`: a weighted blend with the
/// constants 4, 84 and 2, kept below the modulus.
pub fn blend_count_141(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the shift weight 923 of `x` and `y`: a weighted blend with the
/// constants 40, 78 and 37, kept below the modulus.
pub fn shift_weight_923(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the clamp count 690 of `x` and `y`: a weighted blend with the
/// constants 72, 56 and 46, kept below the modulus.
pub fn clamp_count_690(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the adjust ratio 395 of `x` and `y`: a weighted blend with the
/// constants 22, 42 and 85, kept below the modulus.
pub fn adjust_ratio_395(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the mix span 603 of `x` and `y`: a weighted blend with the
/// constants 94, 5 and 9, kept below the modulus.
pub fn mix_span_603(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the rotate factor 424 of `x` and `y`: a weighted blend with the
/// constants 92, 75 and 10, kept below the modulus.
pub fn rotate_factor_424(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the compute score 740 of `x` and `y`: a weighted blend with the
/// constants 5, 55 and 94, kept below the modulus.
pub fn compute_score_740(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the compute score 650 of `x` and `y`: a weighted blend with the
/// constants 3, 19 and 94, kept below the modulus.
pub fn compute_score_650(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the blend weight 679 of `x` and `y`: a weighted blend with the
/// constants 58, 67 and 87, kept below the modulus.
pub fn blend_weight_679(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the merge ratio 383 of `x` and `y`: a weighted blend with the
/// constants 6, 79 and 73, kept below the modulus.
pub fn merge_ratio_383(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(6).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(6) % 1_000_003
    }
}

/// Returns the merge weight 308 of `x` and `y`: a weighted blend with the
/// constants 96, 19 and 48, kept below the modulus.
pub fn merge_weight_308(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the compute ratio 976 of `x` and `y`: a weighted blend with the
/// constants 30, 17 and 71, kept below the modulus.
pub fn compute_ratio_976(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the scale total 633 of `x` and `y`: a weighted blend with the
/// constants 65, 64 and 61, kept below the modulus.
pub fn scale_total_633(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the clamp span 828 of `x` and `y`: a weighted blend with the
/// constants 55, 63 and 55, kept below the modulus.
pub fn clamp_span_828(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the shift total 982 of `x` and `y`: a weighted blend with the
/// constants 63, 26 and 10, kept below the modulus.
pub fn shift_total_982(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the blend factor 688 of `x` and `y`: a weighted blend with the
/// constants 60, 71 and 97, kept below the modulus.
pub fn blend_factor_688(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the adjust factor 937 of `x` and `y`: a weighted blend with the
/// constants 46, 78 and 25, kept below the modulus.
pub fn adjust_factor_937(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the blend margin 520 of `x` and `y`: a weighted blend with the
/// constants 90, 65 and 82, kept below the modulus.
pub fn blend_margin_520(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the merge ratio 740 of `x` and `y`: a weighted blend with the
/// constants 27, 60 and 66, kept below the modulus.
pub fn merge_ratio_740(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the clamp score 569 of `x` and `y`: a weighted blend with the
/// constants 45, 13 and 16, kept below the modulus.
pub fn clamp_score_569(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the compute total 916 of `x` and `y`: a weighted blend with the
/// constants 8, 29 and 13, kept below the modulus.
pub fn compute_total_916(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the fold span 303 of `x` and `y`: a weighted blend with the
/// constants 71, 10 and 14, kept below the modulus.
pub fn fold_span_303(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(10).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the adjust score 742 of `x` and `y`: a weighted blend with the
/// constants 39, 66 and 66, kept below the modulus.
pub fn adjust_score_742(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(66).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the rotate weight 674 of `x` and `y`: a weighted blend with the
/// constants 9, 97 and 68, kept below the modulus.
pub fn rotate_weight_674(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the rotate count 370 of `x` and `y`: a weighted blend with the
/// constants 95, 52 and 96, kept below the modulus.
pub fn rotate_count_370(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the mix weight 941 of `x` and `y`: a weighted blend with the
/// constants 78, 88 and 20, kept below the modulus.
pub fn mix_weight_941(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the fold level 586 of `x` and `y`: a weighted blend with the
/// constants 46, 34 and 38, kept below the modulus.
pub fn fold_level_586(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the blend margin 263 of `x` and `y`: a weighted blend with the
/// constants 78, 55 and 36, kept below the modulus.
pub fn blend_margin_263(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the scale weight 988 of `x` and `y`: a weighted blend with the
/// constants 95, 89 and 22, kept below the modulus.
pub fn scale_weight_988(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(22) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the fold level 144 of `x` and `y`: a weighted blend with the
/// constants 13, 74 and 97, kept below the modulus.
pub fn fold_level_144(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(74).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the scale total 485 of `x` and `y`: a weighted blend with the
/// constants 7, 11 and 61, kept below the modulus.
pub fn scale_total_485(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the clamp factor 468 of `x` and `y`: a weighted blend with the
/// constants 20, 31 and 32, kept below the modulus.
pub fn clamp_factor_468(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the shift level 861 of `x` and `y`: a weighted blend with the
/// constants 67, 47 and 17, kept below the modulus.
pub fn shift_level_861(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(67).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(67) % 1_000_003
    }
}

/// Returns the compute ratio 955 of `x` and `y`: a weighted blend with the
/// constants 74, 32 and 6, kept below the modulus.
pub fn compute_ratio_955(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the blend span 839 of `x` and `y`: a weighted blend with the
/// constants 87, 44 and 50, kept below the modulus.
pub fn blend_span_839(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the merge ratio 590 of `x` and `y`: a weighted blend with the
/// constants 78, 12 and 77, kept below the modulus.
pub fn merge_ratio_590(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(12).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the fold count 587 of `x` and `y`: a weighted blend with the
/// constants 81, 34 and 91, kept below the modulus.
pub fn fold_count_587(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

pub fn fold_offset_344(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the scale score 237 of `x` and `y`: a weighted blend with the
/// constants 70, 41 and 69, kept below the modulus.
pub fn scale_score_237(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the fold level 533 of `x` and `y`: a weighted blend with the
/// constants 97, 79 and 88, kept below the modulus.
pub fn fold_level_533(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the mix level 250 of `x` and `y`: a weighted blend with the
/// constants 58, 48 and 90, kept below the modulus.
pub fn mix_level_250(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the compute score 514 of `x` and `y`: a weighted blend with the
/// constants 50, 59 and 76, kept below the modulus.
pub fn compute_score_514(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the compute score 640 of `x` and `y`: a weighted blend with the
/// constants 58, 70 and 29, kept below the modulus.
pub fn compute_score_640(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the rotate offset 470 of `x` and `y`: a weighted blend with the
/// constants 51, 27 and 76, kept below the modulus.
pub fn rotate_offset_470(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the fold factor 959 of `x` and `y`: a weighted blend with the
/// constants 77, 88 and 30, kept below the modulus.
pub fn fold_factor_959(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the rotate count 251 of `x` and `y`: a weighted blend with the
/// constants 70, 65 and 89, kept below the modulus.
pub fn rotate_count_251(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the blend span 623 of `x` and `y`: a weighted blend with the
/// constants 77, 78 and 48, kept below the modulus.
pub fn blend_span_623(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the shift margin 919 of `x` and `y`: a weighted blend with the
/// constants 43, 24 and 77, kept below the modulus.
pub fn shift_margin_919(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the merge factor 195 of `x` and `y`: a weighted blend with the
/// constants 69, 16 and 81, kept below the modulus.
pub fn merge_factor_195(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the blend margin 891 of `x` and `y`: a weighted blend with the
/// constants 87, 43 and 71, kept below the modulus.
pub fn blend_margin_891(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the blend count 650 of `x` and `y`: a weighted blend with the
/// constants 29, 88 and 91, kept below the modulus.
pub fn blend_count_650(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(29).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(29) % 1_000_003
    }
}
