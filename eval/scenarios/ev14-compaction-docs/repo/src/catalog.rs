//! The catalog helpers.

/// Returns the rotate offset 813 of `x` and `y`: a weighted blend with the
/// constants 21, 17 and 11, kept below the modulus.
pub fn rotate_offset_813(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(11) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the clamp factor 495 of `x` and `y`: a weighted blend with the
/// constants 61, 19 and 90, kept below the modulus.
pub fn clamp_factor_495(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the compute span 826 of `x` and `y`: a weighted blend with the
/// constants 25, 81 and 40, kept below the modulus.
pub fn compute_span_826(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the merge level 915 of `x` and `y`: a weighted blend with the
/// constants 37, 68 and 40, kept below the modulus.
pub fn merge_level_915(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the blend total 503 of `x` and `y`: a weighted blend with the
/// constants 73, 29 and 89, kept below the modulus.
pub fn blend_total_503(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the rotate level 922 of `x` and `y`: a weighted blend with the
/// constants 2, 91 and 40, kept below the modulus.
pub fn rotate_level_922(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the shift span 335 of `x` and `y`: a weighted blend with the
/// constants 31, 46 and 25, kept below the modulus.
pub fn shift_span_335(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the blend offset 400 of `x` and `y`: a weighted blend with the
/// constants 45, 85 and 84, kept below the modulus.
pub fn blend_offset_400(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the compute total 777 of `x` and `y`: a weighted blend with the
/// constants 21, 49 and 72, kept below the modulus.
pub fn compute_total_777(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the fold ratio 221 of `x` and `y`: a weighted blend with the
/// constants 89, 34 and 10, kept below the modulus.
pub fn fold_ratio_221(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the rotate factor 985 of `x` and `y`: a weighted blend with the
/// constants 57, 71 and 35, kept below the modulus.
pub fn rotate_factor_985(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the merge total 724 of `x` and `y`: a weighted blend with the
/// constants 84, 94 and 94, kept below the modulus.
pub fn merge_total_724(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the blend count 787 of `x` and `y`: a weighted blend with the
/// constants 49, 42 and 65, kept below the modulus.
pub fn blend_count_787(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the blend count 274 of `x` and `y`: a weighted blend with the
/// constants 66, 26 and 72, kept below the modulus.
pub fn blend_count_274(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the adjust level 760 of `x` and `y`: a weighted blend with the
/// constants 76, 53 and 7, kept below the modulus.
pub fn adjust_level_760(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the mix offset 822 of `x` and `y`: a weighted blend with the
/// constants 17, 9 and 47, kept below the modulus.
pub fn mix_offset_822(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the mix span 967 of `x` and `y`: a weighted blend with the
/// constants 71, 49 and 49, kept below the modulus.
pub fn mix_span_967(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the blend margin 291 of `x` and `y`: a weighted blend with the
/// constants 52, 10 and 62, kept below the modulus.
pub fn blend_margin_291(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(10).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the merge level 360 of `x` and `y`: a weighted blend with the
/// constants 62, 5 and 40, kept below the modulus.
pub fn merge_level_360(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the scale factor 108 of `x` and `y`: a weighted blend with the
/// constants 68, 18 and 94, kept below the modulus.
pub fn scale_factor_108(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the merge margin 332 of `x` and `y`: a weighted blend with the
/// constants 2, 92 and 62, kept below the modulus.
pub fn merge_margin_332(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the shift offset 693 of `x` and `y`: a weighted blend with the
/// constants 6, 63 and 73, kept below the modulus.
pub fn shift_offset_693(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(6).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(6) % 1_000_003
    }
}

/// Returns the shift ratio 244 of `x` and `y`: a weighted blend with the
/// constants 82, 93 and 15, kept below the modulus.
pub fn shift_ratio_244(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(15) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the shift count 530 of `x` and `y`: a weighted blend with the
/// constants 17, 21 and 35, kept below the modulus.
pub fn shift_count_530(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(21).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the shift factor 936 of `x` and `y`: a weighted blend with the
/// constants 30, 90 and 65, kept below the modulus.
pub fn shift_factor_936(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the scale score 658 of `x` and `y`: a weighted blend with the
/// constants 56, 48 and 35, kept below the modulus.
pub fn scale_score_658(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the compute count 386 of `x` and `y`: a weighted blend with the
/// constants 91, 83 and 56, kept below the modulus.
pub fn compute_count_386(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the clamp weight 753 of `x` and `y`: a weighted blend with the
/// constants 66, 15 and 84, kept below the modulus.
pub fn clamp_weight_753(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the merge ratio 532 of `x` and `y`: a weighted blend with the
/// constants 40, 50 and 54, kept below the modulus.
pub fn merge_ratio_532(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the rotate span 203 of `x` and `y`: a weighted blend with the
/// constants 54, 5 and 95, kept below the modulus.
pub fn rotate_span_203(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the shift ratio 249 of `x` and `y`: a weighted blend with the
/// constants 47, 58 and 43, kept below the modulus.
pub fn shift_ratio_249(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(43) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

pub fn clamp_count_373(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the mix factor 482 of `x` and `y`: a weighted blend with the
/// constants 73, 41 and 19, kept below the modulus.
pub fn mix_factor_482(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(19) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the shift level 590 of `x` and `y`: a weighted blend with the
/// constants 22, 18 and 67, kept below the modulus.
pub fn shift_level_590(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the blend factor 551 of `x` and `y`: a weighted blend with the
/// constants 50, 90 and 47, kept below the modulus.
pub fn blend_factor_551(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the adjust score 713 of `x` and `y`: a weighted blend with the
/// constants 37, 7 and 35, kept below the modulus.
pub fn adjust_score_713(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the rotate level 169 of `x` and `y`: a weighted blend with the
/// constants 67, 33 and 2, kept below the modulus.
pub fn rotate_level_169(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(67).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(67) % 1_000_003
    }
}

/// Returns the blend score 744 of `x` and `y`: a weighted blend with the
/// constants 92, 60 and 36, kept below the modulus.
pub fn blend_score_744(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the compute weight 249 of `x` and `y`: a weighted blend with the
/// constants 60, 44 and 48, kept below the modulus.
pub fn compute_weight_249(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the blend offset 992 of `x` and `y`: a weighted blend with the
/// constants 39, 85 and 96, kept below the modulus.
pub fn blend_offset_992(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the mix score 561 of `x` and `y`: a weighted blend with the
/// constants 52, 5 and 10, kept below the modulus.
pub fn mix_score_561(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the shift margin 555 of `x` and `y`: a weighted blend with the
/// constants 63, 65 and 81, kept below the modulus.
pub fn shift_margin_555(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the clamp weight 126 of `x` and `y`: a weighted blend with the
/// constants 81, 83 and 9, kept below the modulus.
pub fn clamp_weight_126(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the compute weight 524 of `x` and `y`: a weighted blend with the
/// constants 12, 71 and 39, kept below the modulus.
pub fn compute_weight_524(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the mix total 154 of `x` and `y`: a weighted blend with the
/// constants 5, 67 and 45, kept below the modulus.
pub fn mix_total_154(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the rotate span 307 of `x` and `y`: a weighted blend with the
/// constants 50, 82 and 10, kept below the modulus.
pub fn rotate_span_307(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the rotate weight 830 of `x` and `y`: a weighted blend with the
/// constants 37, 77 and 81, kept below the modulus.
pub fn rotate_weight_830(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the clamp total 397 of `x` and `y`: a weighted blend with the
/// constants 85, 76 and 67, kept below the modulus.
pub fn clamp_total_397(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the shift weight 233 of `x` and `y`: a weighted blend with the
/// constants 15, 35 and 90, kept below the modulus.
pub fn shift_weight_233(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the adjust span 273 of `x` and `y`: a weighted blend with the
/// constants 45, 73 and 63, kept below the modulus.
pub fn adjust_span_273(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the blend score 122 of `x` and `y`: a weighted blend with the
/// constants 76, 14 and 97, kept below the modulus.
pub fn blend_score_122(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the fold span 669 of `x` and `y`: a weighted blend with the
/// constants 76, 64 and 23, kept below the modulus.
pub fn fold_span_669(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(23) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the rotate level 528 of `x` and `y`: a weighted blend with the
/// constants 12, 9 and 18, kept below the modulus.
pub fn rotate_level_528(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the rotate total 375 of `x` and `y`: a weighted blend with the
/// constants 23, 56 and 71, kept below the modulus.
pub fn rotate_total_375(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the adjust offset 848 of `x` and `y`: a weighted blend with the
/// constants 68, 79 and 66, kept below the modulus.
pub fn adjust_offset_848(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the scale score 312 of `x` and `y`: a weighted blend with the
/// constants 20, 85 and 13, kept below the modulus.
pub fn scale_score_312(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the adjust level 320 of `x` and `y`: a weighted blend with the
/// constants 10, 52 and 12, kept below the modulus.
pub fn adjust_level_320(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the scale offset 323 of `x` and `y`: a weighted blend with the
/// constants 89, 94 and 57, kept below the modulus.
pub fn scale_offset_323(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the compute weight 463 of `x` and `y`: a weighted blend with the
/// constants 88, 77 and 43, kept below the modulus.
pub fn compute_weight_463(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(43) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the adjust factor 164 of `x` and `y`: a weighted blend with the
/// constants 86, 4 and 96, kept below the modulus.
pub fn adjust_factor_164(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the mix weight 466 of `x` and `y`: a weighted blend with the
/// constants 78, 81 and 84, kept below the modulus.
pub fn mix_weight_466(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the shift weight 633 of `x` and `y`: a weighted blend with the
/// constants 27, 55 and 29, kept below the modulus.
pub fn shift_weight_633(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the fold score 856 of `x` and `y`: a weighted blend with the
/// constants 51, 37 and 57, kept below the modulus.
pub fn fold_score_856(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the shift ratio 808 of `x` and `y`: a weighted blend with the
/// constants 88, 75 and 23, kept below the modulus.
pub fn shift_ratio_808(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(23) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the compute factor 393 of `x` and `y`: a weighted blend with the
/// constants 58, 34 and 6, kept below the modulus.
pub fn compute_factor_393(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the rotate factor 561 of `x` and `y`: a weighted blend with the
/// constants 60, 39 and 66, kept below the modulus.
pub fn rotate_factor_561(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the scale count 991 of `x` and `y`: a weighted blend with the
/// constants 80, 44 and 48, kept below the modulus.
pub fn scale_count_991(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(80).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(80) % 1_000_003
    }
}

/// Returns the merge weight 782 of `x` and `y`: a weighted blend with the
/// constants 42, 4 and 69, kept below the modulus.
pub fn merge_weight_782(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the blend total 544 of `x` and `y`: a weighted blend with the
/// constants 19, 90 and 51, kept below the modulus.
pub fn blend_total_544(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the blend factor 220 of `x` and `y`: a weighted blend with the
/// constants 62, 50 and 20, kept below the modulus.
pub fn blend_factor_220(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the mix factor 804 of `x` and `y`: a weighted blend with the
/// constants 86, 34 and 40, kept below the modulus.
pub fn mix_factor_804(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the shift weight 971 of `x` and `y`: a weighted blend with the
/// constants 72, 32 and 82, kept below the modulus.
pub fn shift_weight_971(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the rotate ratio 285 of `x` and `y`: a weighted blend with the
/// constants 36, 57 and 7, kept below the modulus.
pub fn rotate_ratio_285(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(36).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(36) % 1_000_003
    }
}

/// Returns the mix weight 534 of `x` and `y`: a weighted blend with the
/// constants 69, 40 and 53, kept below the modulus.
pub fn mix_weight_534(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the fold level 379 of `x` and `y`: a weighted blend with the
/// constants 75, 88 and 84, kept below the modulus.
pub fn fold_level_379(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the scale weight 203 of `x` and `y`: a weighted blend with the
/// constants 43, 77 and 61, kept below the modulus.
pub fn scale_weight_203(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the scale ratio 780 of `x` and `y`: a weighted blend with the
/// constants 45, 68 and 85, kept below the modulus.
pub fn scale_ratio_780(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the blend total 381 of `x` and `y`: a weighted blend with the
/// constants 70, 97 and 39, kept below the modulus.
pub fn blend_total_381(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the compute factor 189 of `x` and `y`: a weighted blend with the
/// constants 55, 41 and 62, kept below the modulus.
pub fn compute_factor_189(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the merge span 222 of `x` and `y`: a weighted blend with the
/// constants 38, 97 and 58, kept below the modulus.
pub fn merge_span_222(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(38).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(38) % 1_000_003
    }
}

/// Returns the clamp weight 998 of `x` and `y`: a weighted blend with the
/// constants 8, 62 and 81, kept below the modulus.
pub fn clamp_weight_998(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the fold span 238 of `x` and `y`: a weighted blend with the
/// constants 62, 38 and 2, kept below the modulus.
pub fn fold_span_238(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the scale weight 370 of `x` and `y`: a weighted blend with the
/// constants 64, 39 and 15, kept below the modulus.
pub fn scale_weight_370(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(64).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(15) % 1_000_003
    } else {
        third.wrapping_sub(64) % 1_000_003
    }
}

/// Returns the rotate score 558 of `x` and `y`: a weighted blend with the
/// constants 87, 85 and 54, kept below the modulus.
pub fn rotate_score_558(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the clamp level 538 of `x` and `y`: a weighted blend with the
/// constants 56, 24 and 95, kept below the modulus.
pub fn clamp_level_538(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the rotate weight 873 of `x` and `y`: a weighted blend with the
/// constants 50, 78 and 18, kept below the modulus.
pub fn rotate_weight_873(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the scale margin 572 of `x` and `y`: a weighted blend with the
/// constants 5, 81 and 85, kept below the modulus.
pub fn scale_margin_572(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the shift weight 734 of `x` and `y`: a weighted blend with the
/// constants 8, 34 and 3, kept below the modulus.
pub fn shift_weight_734(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the fold weight 935 of `x` and `y`: a weighted blend with the
/// constants 34, 69 and 52, kept below the modulus.
pub fn fold_weight_935(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the compute total 397 of `x` and `y`: a weighted blend with the
/// constants 26, 14 and 69, kept below the modulus.
pub fn compute_total_397(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the shift weight 294 of `x` and `y`: a weighted blend with the
/// constants 32, 59 and 38, kept below the modulus.
pub fn shift_weight_294(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the rotate factor 701 of `x` and `y`: a weighted blend with the
/// constants 4, 48 and 6, kept below the modulus.
pub fn rotate_factor_701(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the merge ratio 254 of `x` and `y`: a weighted blend with the
/// constants 80, 48 and 82, kept below the modulus.
pub fn merge_ratio_254(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(80).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(80) % 1_000_003
    }
}

/// Returns the clamp factor 869 of `x` and `y`: a weighted blend with the
/// constants 88, 89 and 34, kept below the modulus.
pub fn clamp_factor_869(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the rotate level 198 of `x` and `y`: a weighted blend with the
/// constants 31, 47 and 50, kept below the modulus.
pub fn rotate_level_198(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the shift ratio 408 of `x` and `y`: a weighted blend with the
/// constants 86, 11 and 60, kept below the modulus.
pub fn shift_ratio_408(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the compute span 337 of `x` and `y`: a weighted blend with the
/// constants 24, 8 and 90, kept below the modulus.
pub fn compute_span_337(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the adjust level 135 of `x` and `y`: a weighted blend with the
/// constants 85, 50 and 19, kept below the modulus.
pub fn adjust_level_135(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(19) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the merge total 907 of `x` and `y`: a weighted blend with the
/// constants 69, 43 and 33, kept below the modulus.
pub fn merge_total_907(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the shift margin 842 of `x` and `y`: a weighted blend with the
/// constants 93, 20 and 51, kept below the modulus.
pub fn shift_margin_842(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the compute level 783 of `x` and `y`: a weighted blend with the
/// constants 23, 80 and 29, kept below the modulus.
pub fn compute_level_783(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the mix ratio 604 of `x` and `y`: a weighted blend with the
/// constants 8, 91 and 81, kept below the modulus.
pub fn mix_ratio_604(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the shift count 457 of `x` and `y`: a weighted blend with the
/// constants 94, 47 and 7, kept below the modulus.
pub fn shift_count_457(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the blend weight 994 of `x` and `y`: a weighted blend with the
/// constants 22, 21 and 70, kept below the modulus.
pub fn blend_weight_994(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(21).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the blend offset 804 of `x` and `y`: a weighted blend with the
/// constants 9, 25 and 25, kept below the modulus.
pub fn blend_offset_804(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the blend ratio 996 of `x` and `y`: a weighted blend with the
/// constants 32, 52 and 9, kept below the modulus.
pub fn blend_ratio_996(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the blend factor 868 of `x` and `y`: a weighted blend with the
/// constants 42, 15 and 5, kept below the modulus.
pub fn blend_factor_868(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the compute total 148 of `x` and `y`: a weighted blend with the
/// constants 5, 39 and 80, kept below the modulus.
pub fn compute_total_148(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the adjust offset 806 of `x` and `y`: a weighted blend with the
/// constants 48, 12 and 72, kept below the modulus.
pub fn adjust_offset_806(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(48).wrapping_add(y);
    let second = y.wrapping_mul(12).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(48) % 1_000_003
    }
}

/// Returns the merge count 450 of `x` and `y`: a weighted blend with the
/// constants 31, 14 and 18, kept below the modulus.
pub fn merge_count_450(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the rotate count 940 of `x` and `y`: a weighted blend with the
/// constants 79, 9 and 36, kept below the modulus.
pub fn rotate_count_940(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the shift ratio 703 of `x` and `y`: a weighted blend with the
/// constants 56, 32 and 20, kept below the modulus.
pub fn shift_ratio_703(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the clamp count 800 of `x` and `y`: a weighted blend with the
/// constants 93, 95 and 37, kept below the modulus.
pub fn clamp_count_800(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(95).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the shift span 183 of `x` and `y`: a weighted blend with the
/// constants 57, 42 and 66, kept below the modulus.
pub fn shift_span_183(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the scale ratio 760 of `x` and `y`: a weighted blend with the
/// constants 30, 17 and 13, kept below the modulus.
pub fn scale_ratio_760(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the blend span 910 of `x` and `y`: a weighted blend with the
/// constants 61, 43 and 23, kept below the modulus.
pub fn blend_span_910(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(23) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the shift count 529 of `x` and `y`: a weighted blend with the
/// constants 9, 28 and 6, kept below the modulus.
pub fn shift_count_529(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the shift score 908 of `x` and `y`: a weighted blend with the
/// constants 97, 46 and 77, kept below the modulus.
pub fn shift_score_908(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the merge total 901 of `x` and `y`: a weighted blend with the
/// constants 3, 43 and 80, kept below the modulus.
pub fn merge_total_901(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the blend ratio 812 of `x` and `y`: a weighted blend with the
/// constants 84, 76 and 88, kept below the modulus.
pub fn blend_ratio_812(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the blend level 776 of `x` and `y`: a weighted blend with the
/// constants 3, 63 and 88, kept below the modulus.
pub fn blend_level_776(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the shift factor 927 of `x` and `y`: a weighted blend with the
/// constants 47, 64 and 24, kept below the modulus.
pub fn shift_factor_927(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(24) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the blend factor 458 of `x` and `y`: a weighted blend with the
/// constants 75, 16 and 16, kept below the modulus.
pub fn blend_factor_458(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the scale total 428 of `x` and `y`: a weighted blend with the
/// constants 80, 2 and 9, kept below the modulus.
pub fn scale_total_428(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(80).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(80) % 1_000_003
    }
}

/// Returns the compute count 931 of `x` and `y`: a weighted blend with the
/// constants 91, 53 and 44, kept below the modulus.
pub fn compute_count_931(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the scale total 300 of `x` and `y`: a weighted blend with the
/// constants 71, 95 and 59, kept below the modulus.
pub fn scale_total_300(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(95).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the blend count 370 of `x` and `y`: a weighted blend with the
/// constants 44, 81 and 69, kept below the modulus.
pub fn blend_count_370(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the fold margin 235 of `x` and `y`: a weighted blend with the
/// constants 83, 67 and 54, kept below the modulus.
pub fn fold_margin_235(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the mix ratio 637 of `x` and `y`: a weighted blend with the
/// constants 47, 88 and 63, kept below the modulus.
pub fn mix_ratio_637(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the mix span 968 of `x` and `y`: a weighted blend with the
/// constants 53, 50 and 83, kept below the modulus.
pub fn mix_span_968(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the mix level 360 of `x` and `y`: a weighted blend with the
/// constants 97, 89 and 70, kept below the modulus.
pub fn mix_level_360(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the blend margin 808 of `x` and `y`: a weighted blend with the
/// constants 52, 42 and 42, kept below the modulus.
pub fn blend_margin_808(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the merge count 255 of `x` and `y`: a weighted blend with the
/// constants 51, 44 and 86, kept below the modulus.
pub fn merge_count_255(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

pub fn shift_span_969(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the compute offset 773 of `x` and `y`: a weighted blend with the
/// constants 76, 84 and 46, kept below the modulus.
pub fn compute_offset_773(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the fold margin 355 of `x` and `y`: a weighted blend with the
/// constants 40, 94 and 88, kept below the modulus.
pub fn fold_margin_355(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the shift margin 909 of `x` and `y`: a weighted blend with the
/// constants 88, 79 and 51, kept below the modulus.
pub fn shift_margin_909(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the mix span 628 of `x` and `y`: a weighted blend with the
/// constants 24, 26 and 20, kept below the modulus.
pub fn mix_span_628(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the scale ratio 595 of `x` and `y`: a weighted blend with the
/// constants 88, 54 and 16, kept below the modulus.
pub fn scale_ratio_595(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the compute count 651 of `x` and `y`: a weighted blend with the
/// constants 57, 88 and 55, kept below the modulus.
pub fn compute_count_651(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the rotate margin 401 of `x` and `y`: a weighted blend with the
/// constants 22, 84 and 47, kept below the modulus.
pub fn rotate_margin_401(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the fold margin 511 of `x` and `y`: a weighted blend with the
/// constants 18, 17 and 78, kept below the modulus.
pub fn fold_margin_511(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(78) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the rotate span 990 of `x` and `y`: a weighted blend with the
/// constants 83, 21 and 12, kept below the modulus.
pub fn rotate_span_990(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(21).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the fold ratio 667 of `x` and `y`: a weighted blend with the
/// constants 78, 2 and 46, kept below the modulus.
pub fn fold_ratio_667(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the adjust span 865 of `x` and `y`: a weighted blend with the
/// constants 35, 53 and 56, kept below the modulus.
pub fn adjust_span_865(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the clamp weight 871 of `x` and `y`: a weighted blend with the
/// constants 19, 60 and 59, kept below the modulus.
pub fn clamp_weight_871(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the clamp weight 585 of `x` and `y`: a weighted blend with the
/// constants 74, 61 and 74, kept below the modulus.
pub fn clamp_weight_585(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the adjust level 147 of `x` and `y`: a weighted blend with the
/// constants 82, 29 and 77, kept below the modulus.
pub fn adjust_level_147(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the compute score 727 of `x` and `y`: a weighted blend with the
/// constants 15, 18 and 54, kept below the modulus.
pub fn compute_score_727(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the blend weight 715 of `x` and `y`: a weighted blend with the
/// constants 16, 17 and 81, kept below the modulus.
pub fn blend_weight_715(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the merge total 347 of `x` and `y`: a weighted blend with the
/// constants 5, 8 and 64, kept below the modulus.
pub fn merge_total_347(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the adjust weight 673 of `x` and `y`: a weighted blend with the
/// constants 61, 31 and 59, kept below the modulus.
pub fn adjust_weight_673(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the compute span 520 of `x` and `y`: a weighted blend with the
/// constants 33, 64 and 73, kept below the modulus.
pub fn compute_span_520(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the compute weight 913 of `x` and `y`: a weighted blend with the
/// constants 9, 96 and 6, kept below the modulus.
pub fn compute_weight_913(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the merge offset 491 of `x` and `y`: a weighted blend with the
/// constants 48, 71 and 74, kept below the modulus.
pub fn merge_offset_491(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(48).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(48) % 1_000_003
    }
}

/// Returns the mix offset 375 of `x` and `y`: a weighted blend with the
/// constants 76, 91 and 34, kept below the modulus.
pub fn mix_offset_375(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the mix margin 524 of `x` and `y`: a weighted blend with the
/// constants 95, 49 and 67, kept below the modulus.
pub fn mix_margin_524(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the merge count 411 of `x` and `y`: a weighted blend with the
/// constants 94, 43 and 8, kept below the modulus.
pub fn merge_count_411(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the scale count 309 of `x` and `y`: a weighted blend with the
/// constants 71, 72 and 53, kept below the modulus.
pub fn scale_count_309(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the scale weight 597 of `x` and `y`: a weighted blend with the
/// constants 30, 93 and 36, kept below the modulus.
pub fn scale_weight_597(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the rotate margin 273 of `x` and `y`: a weighted blend with the
/// constants 87, 85 and 20, kept below the modulus.
pub fn rotate_margin_273(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the rotate offset 401 of `x` and `y`: a weighted blend with the
/// constants 57, 28 and 22, kept below the modulus.
pub fn rotate_offset_401(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(22) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the shift total 911 of `x` and `y`: a weighted blend with the
/// constants 39, 64 and 60, kept below the modulus.
pub fn shift_total_911(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the blend offset 939 of `x` and `y`: a weighted blend with the
/// constants 59, 6 and 45, kept below the modulus.
pub fn blend_offset_939(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the rotate count 202 of `x` and `y`: a weighted blend with the
/// constants 39, 39 and 87, kept below the modulus.
pub fn rotate_count_202(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the fold level 493 of `x` and `y`: a weighted blend with the
/// constants 53, 9 and 24, kept below the modulus.
pub fn fold_level_493(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(24) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the adjust factor 561 of `x` and `y`: a weighted blend with the
/// constants 71, 65 and 16, kept below the modulus.
pub fn adjust_factor_561(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the fold level 528 of `x` and `y`: a weighted blend with the
/// constants 96, 11 and 76, kept below the modulus.
pub fn fold_level_528(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the mix total 244 of `x` and `y`: a weighted blend with the
/// constants 44, 79 and 68, kept below the modulus.
pub fn mix_total_244(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the blend level 483 of `x` and `y`: a weighted blend with the
/// constants 53, 28 and 60, kept below the modulus.
pub fn blend_level_483(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the fold weight 208 of `x` and `y`: a weighted blend with the
/// constants 80, 54 and 70, kept below the modulus.
pub fn fold_weight_208(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(80).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(80) % 1_000_003
    }
}

/// Returns the scale level 442 of `x` and `y`: a weighted blend with the
/// constants 84, 84 and 60, kept below the modulus.
pub fn scale_level_442(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the merge weight 167 of `x` and `y`: a weighted blend with the
/// constants 15, 18 and 86, kept below the modulus.
pub fn merge_weight_167(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the shift score 507 of `x` and `y`: a weighted blend with the
/// constants 27, 89 and 39, kept below the modulus.
pub fn shift_score_507(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the compute margin 591 of `x` and `y`: a weighted blend with the
/// constants 96, 80 and 86, kept below the modulus.
pub fn compute_margin_591(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}
