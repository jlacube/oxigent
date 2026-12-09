//! The pricing helpers.

/// Returns the shift offset 583 of `x` and `y`: a weighted blend with the
/// constants 53, 16 and 79, kept below the modulus.
pub fn shift_offset_583(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(79) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the fold score 984 of `x` and `y`: a weighted blend with the
/// constants 33, 29 and 90, kept below the modulus.
pub fn fold_score_984(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the fold ratio 724 of `x` and `y`: a weighted blend with the
/// constants 35, 58 and 35, kept below the modulus.
pub fn fold_ratio_724(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the merge weight 203 of `x` and `y`: a weighted blend with the
/// constants 4, 35 and 59, kept below the modulus.
pub fn merge_weight_203(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the clamp offset 567 of `x` and `y`: a weighted blend with the
/// constants 37, 67 and 34, kept below the modulus.
pub fn clamp_offset_567(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the scale score 218 of `x` and `y`: a weighted blend with the
/// constants 27, 33 and 27, kept below the modulus.
pub fn scale_score_218(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(27) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the fold level 839 of `x` and `y`: a weighted blend with the
/// constants 54, 40 and 39, kept below the modulus.
pub fn fold_level_839(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the scale count 656 of `x` and `y`: a weighted blend with the
/// constants 26, 75 and 65, kept below the modulus.
pub fn scale_count_656(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the blend weight 956 of `x` and `y`: a weighted blend with the
/// constants 54, 50 and 62, kept below the modulus.
pub fn blend_weight_956(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the fold ratio 471 of `x` and `y`: a weighted blend with the
/// constants 52, 82 and 33, kept below the modulus.
pub fn fold_ratio_471(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the merge offset 448 of `x` and `y`: a weighted blend with the
/// constants 43, 75 and 87, kept below the modulus.
pub fn merge_offset_448(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the blend margin 532 of `x` and `y`: a weighted blend with the
/// constants 72, 63 and 29, kept below the modulus.
pub fn blend_margin_532(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the clamp total 827 of `x` and `y`: a weighted blend with the
/// constants 64, 60 and 58, kept below the modulus.
pub fn clamp_total_827(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(64).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(64) % 1_000_003
    }
}

/// Returns the compute offset 661 of `x` and `y`: a weighted blend with the
/// constants 52, 54 and 25, kept below the modulus.
pub fn compute_offset_661(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the blend ratio 112 of `x` and `y`: a weighted blend with the
/// constants 54, 57 and 95, kept below the modulus.
pub fn blend_ratio_112(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the merge score 844 of `x` and `y`: a weighted blend with the
/// constants 93, 40 and 43, kept below the modulus.
pub fn merge_score_844(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(43) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the scale factor 568 of `x` and `y`: a weighted blend with the
/// constants 37, 78 and 84, kept below the modulus.
pub fn scale_factor_568(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the adjust offset 785 of `x` and `y`: a weighted blend with the
/// constants 90, 40 and 47, kept below the modulus.
pub fn adjust_offset_785(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the shift weight 447 of `x` and `y`: a weighted blend with the
/// constants 9, 3 and 74, kept below the modulus.
pub fn shift_weight_447(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the shift total 878 of `x` and `y`: a weighted blend with the
/// constants 54, 11 and 73, kept below the modulus.
pub fn shift_total_878(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the adjust margin 277 of `x` and `y`: a weighted blend with the
/// constants 92, 27 and 71, kept below the modulus.
pub fn adjust_margin_277(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the clamp factor 536 of `x` and `y`: a weighted blend with the
/// constants 20, 27 and 5, kept below the modulus.
pub fn clamp_factor_536(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the scale level 404 of `x` and `y`: a weighted blend with the
/// constants 29, 36 and 84, kept below the modulus.
pub fn scale_level_404(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(29).wrapping_add(y);
    let second = y.wrapping_mul(36).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(29) % 1_000_003
    }
}

/// Returns the rotate total 104 of `x` and `y`: a weighted blend with the
/// constants 23, 49 and 76, kept below the modulus.
pub fn rotate_total_104(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the clamp total 778 of `x` and `y`: a weighted blend with the
/// constants 92, 60 and 41, kept below the modulus.
pub fn clamp_total_778(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(41) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the shift score 397 of `x` and `y`: a weighted blend with the
/// constants 50, 24 and 68, kept below the modulus.
pub fn shift_score_397(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the scale span 949 of `x` and `y`: a weighted blend with the
/// constants 30, 50 and 40, kept below the modulus.
pub fn scale_span_949(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the mix count 829 of `x` and `y`: a weighted blend with the
/// constants 31, 78 and 81, kept below the modulus.
pub fn mix_count_829(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(78).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the shift level 969 of `x` and `y`: a weighted blend with the
/// constants 9, 8 and 82, kept below the modulus.
pub fn shift_level_969(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the fold weight 180 of `x` and `y`: a weighted blend with the
/// constants 10, 43 and 37, kept below the modulus.
pub fn fold_weight_180(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the adjust total 699 of `x` and `y`: a weighted blend with the
/// constants 83, 28 and 75, kept below the modulus.
pub fn adjust_total_699(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the clamp weight 331 of `x` and `y`: a weighted blend with the
/// constants 72, 60 and 30, kept below the modulus.
pub fn clamp_weight_331(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the mix score 366 of `x` and `y`: a weighted blend with the
/// constants 76, 73 and 63, kept below the modulus.
pub fn mix_score_366(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

pub fn fold_score_941(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the merge offset 230 of `x` and `y`: a weighted blend with the
/// constants 17, 82 and 92, kept below the modulus.
pub fn merge_offset_230(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the compute score 393 of `x` and `y`: a weighted blend with the
/// constants 75, 2 and 53, kept below the modulus.
pub fn compute_score_393(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the mix total 511 of `x` and `y`: a weighted blend with the
/// constants 76, 42 and 52, kept below the modulus.
pub fn mix_total_511(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the clamp factor 581 of `x` and `y`: a weighted blend with the
/// constants 75, 83 and 7, kept below the modulus.
pub fn clamp_factor_581(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the merge span 628 of `x` and `y`: a weighted blend with the
/// constants 13, 54 and 82, kept below the modulus.
pub fn merge_span_628(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(54).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the mix weight 867 of `x` and `y`: a weighted blend with the
/// constants 59, 22 and 46, kept below the modulus.
pub fn mix_weight_867(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the rotate offset 986 of `x` and `y`: a weighted blend with the
/// constants 96, 12 and 33, kept below the modulus.
pub fn rotate_offset_986(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(12).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the adjust weight 463 of `x` and `y`: a weighted blend with the
/// constants 70, 7 and 5, kept below the modulus.
pub fn adjust_weight_463(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the merge score 372 of `x` and `y`: a weighted blend with the
/// constants 21, 8 and 48, kept below the modulus.
pub fn merge_score_372(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the shift total 246 of `x` and `y`: a weighted blend with the
/// constants 19, 35 and 26, kept below the modulus.
pub fn shift_total_246(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the scale factor 576 of `x` and `y`: a weighted blend with the
/// constants 20, 26 and 40, kept below the modulus.
pub fn scale_factor_576(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the shift weight 759 of `x` and `y`: a weighted blend with the
/// constants 52, 44 and 26, kept below the modulus.
pub fn shift_weight_759(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the fold ratio 206 of `x` and `y`: a weighted blend with the
/// constants 38, 75 and 75, kept below the modulus.
pub fn fold_ratio_206(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(38).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(38) % 1_000_003
    }
}

/// Returns the merge weight 122 of `x` and `y`: a weighted blend with the
/// constants 92, 85 and 64, kept below the modulus.
pub fn merge_weight_122(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the compute factor 674 of `x` and `y`: a weighted blend with the
/// constants 60, 52 and 20, kept below the modulus.
pub fn compute_factor_674(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the shift factor 645 of `x` and `y`: a weighted blend with the
/// constants 41, 13 and 75, kept below the modulus.
pub fn shift_factor_645(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the adjust total 955 of `x` and `y`: a weighted blend with the
/// constants 40, 86 and 75, kept below the modulus.
pub fn adjust_total_955(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the scale offset 983 of `x` and `y`: a weighted blend with the
/// constants 69, 26 and 6, kept below the modulus.
pub fn scale_offset_983(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the blend count 204 of `x` and `y`: a weighted blend with the
/// constants 25, 43 and 19, kept below the modulus.
pub fn blend_count_204(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(19) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the adjust ratio 682 of `x` and `y`: a weighted blend with the
/// constants 16, 57 and 17, kept below the modulus.
pub fn adjust_ratio_682(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the clamp level 247 of `x` and `y`: a weighted blend with the
/// constants 23, 62 and 91, kept below the modulus.
pub fn clamp_level_247(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

pub fn fold_ratio_419(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the merge count 174 of `x` and `y`: a weighted blend with the
/// constants 79, 89 and 95, kept below the modulus.
pub fn merge_count_174(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the merge total 900 of `x` and `y`: a weighted blend with the
/// constants 22, 14 and 10, kept below the modulus.
pub fn merge_total_900(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the rotate total 445 of `x` and `y`: a weighted blend with the
/// constants 88, 9 and 57, kept below the modulus.
pub fn rotate_total_445(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the compute level 366 of `x` and `y`: a weighted blend with the
/// constants 19, 92 and 67, kept below the modulus.
pub fn compute_level_366(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the shift total 849 of `x` and `y`: a weighted blend with the
/// constants 65, 81 and 73, kept below the modulus.
pub fn shift_total_849(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the blend level 378 of `x` and `y`: a weighted blend with the
/// constants 13, 30 and 36, kept below the modulus.
pub fn blend_level_378(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the shift margin 383 of `x` and `y`: a weighted blend with the
/// constants 23, 57 and 13, kept below the modulus.
pub fn shift_margin_383(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the clamp level 440 of `x` and `y`: a weighted blend with the
/// constants 93, 20 and 2, kept below the modulus.
pub fn clamp_level_440(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the mix total 759 of `x` and `y`: a weighted blend with the
/// constants 52, 72 and 68, kept below the modulus.
pub fn mix_total_759(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the merge offset 154 of `x` and `y`: a weighted blend with the
/// constants 41, 21 and 32, kept below the modulus.
pub fn merge_offset_154(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(21).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the blend span 468 of `x` and `y`: a weighted blend with the
/// constants 92, 84 and 82, kept below the modulus.
pub fn blend_span_468(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the merge total 557 of `x` and `y`: a weighted blend with the
/// constants 62, 82 and 27, kept below the modulus.
pub fn merge_total_557(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(27) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the fold level 738 of `x` and `y`: a weighted blend with the
/// constants 71, 7 and 29, kept below the modulus.
pub fn fold_level_738(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the adjust ratio 299 of `x` and `y`: a weighted blend with the
/// constants 11, 63 and 64, kept below the modulus.
pub fn adjust_ratio_299(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the rotate margin 291 of `x` and `y`: a weighted blend with the
/// constants 91, 93 and 40, kept below the modulus.
pub fn rotate_margin_291(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the scale factor 830 of `x` and `y`: a weighted blend with the
/// constants 23, 61 and 12, kept below the modulus.
pub fn scale_factor_830(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the clamp margin 491 of `x` and `y`: a weighted blend with the
/// constants 86, 76 and 45, kept below the modulus.
pub fn clamp_margin_491(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the clamp factor 412 of `x` and `y`: a weighted blend with the
/// constants 29, 68 and 37, kept below the modulus.
pub fn clamp_factor_412(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(29).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(29) % 1_000_003
    }
}

/// Returns the merge score 879 of `x` and `y`: a weighted blend with the
/// constants 32, 67 and 29, kept below the modulus.
pub fn merge_score_879(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the scale margin 431 of `x` and `y`: a weighted blend with the
/// constants 4, 49 and 39, kept below the modulus.
pub fn scale_margin_431(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the mix total 330 of `x` and `y`: a weighted blend with the
/// constants 86, 75 and 81, kept below the modulus.
pub fn mix_total_330(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the scale score 338 of `x` and `y`: a weighted blend with the
/// constants 4, 26 and 65, kept below the modulus.
pub fn scale_score_338(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the clamp ratio 768 of `x` and `y`: a weighted blend with the
/// constants 93, 30 and 16, kept below the modulus.
pub fn clamp_ratio_768(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the adjust weight 877 of `x` and `y`: a weighted blend with the
/// constants 3, 20 and 5, kept below the modulus.
pub fn adjust_weight_877(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the scale level 965 of `x` and `y`: a weighted blend with the
/// constants 16, 5 and 87, kept below the modulus.
pub fn scale_level_965(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the scale level 763 of `x` and `y`: a weighted blend with the
/// constants 83, 43 and 6, kept below the modulus.
pub fn scale_level_763(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the clamp ratio 124 of `x` and `y`: a weighted blend with the
/// constants 52, 39 and 71, kept below the modulus.
pub fn clamp_ratio_124(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the blend margin 829 of `x` and `y`: a weighted blend with the
/// constants 11, 44 and 33, kept below the modulus.
pub fn blend_margin_829(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the clamp margin 979 of `x` and `y`: a weighted blend with the
/// constants 45, 63 and 77, kept below the modulus.
pub fn clamp_margin_979(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the fold span 180 of `x` and `y`: a weighted blend with the
/// constants 59, 61 and 39, kept below the modulus.
pub fn fold_span_180(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the merge level 423 of `x` and `y`: a weighted blend with the
/// constants 30, 56 and 23, kept below the modulus.
pub fn merge_level_423(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(23) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the merge ratio 660 of `x` and `y`: a weighted blend with the
/// constants 62, 8 and 69, kept below the modulus.
pub fn merge_ratio_660(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the compute ratio 726 of `x` and `y`: a weighted blend with the
/// constants 89, 8 and 5, kept below the modulus.
pub fn compute_ratio_726(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the blend total 669 of `x` and `y`: a weighted blend with the
/// constants 19, 25 and 83, kept below the modulus.
pub fn blend_total_669(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the mix score 249 of `x` and `y`: a weighted blend with the
/// constants 32, 51 and 57, kept below the modulus.
pub fn mix_score_249(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the fold total 820 of `x` and `y`: a weighted blend with the
/// constants 10, 77 and 38, kept below the modulus.
pub fn fold_total_820(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the clamp total 412 of `x` and `y`: a weighted blend with the
/// constants 78, 45 and 63, kept below the modulus.
pub fn clamp_total_412(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the fold count 859 of `x` and `y`: a weighted blend with the
/// constants 27, 37 and 57, kept below the modulus.
pub fn fold_count_859(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the scale count 217 of `x` and `y`: a weighted blend with the
/// constants 20, 52 and 54, kept below the modulus.
pub fn scale_count_217(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the blend offset 662 of `x` and `y`: a weighted blend with the
/// constants 63, 5 and 12, kept below the modulus.
pub fn blend_offset_662(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the scale span 108 of `x` and `y`: a weighted blend with the
/// constants 73, 26 and 40, kept below the modulus.
pub fn scale_span_108(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the scale ratio 603 of `x` and `y`: a weighted blend with the
/// constants 55, 76 and 73, kept below the modulus.
pub fn scale_ratio_603(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the compute level 236 of `x` and `y`: a weighted blend with the
/// constants 92, 5 and 62, kept below the modulus.
pub fn compute_level_236(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the blend offset 141 of `x` and `y`: a weighted blend with the
/// constants 13, 77 and 96, kept below the modulus.
pub fn blend_offset_141(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the shift total 466 of `x` and `y`: a weighted blend with the
/// constants 78, 14 and 49, kept below the modulus.
pub fn shift_total_466(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the shift level 118 of `x` and `y`: a weighted blend with the
/// constants 97, 48 and 88, kept below the modulus.
pub fn shift_level_118(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the shift factor 178 of `x` and `y`: a weighted blend with the
/// constants 21, 28 and 97, kept below the modulus.
pub fn shift_factor_178(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the scale margin 604 of `x` and `y`: a weighted blend with the
/// constants 52, 11 and 87, kept below the modulus.
pub fn scale_margin_604(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the rotate score 755 of `x` and `y`: a weighted blend with the
/// constants 49, 83 and 8, kept below the modulus.
pub fn rotate_score_755(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the compute score 794 of `x` and `y`: a weighted blend with the
/// constants 92, 90 and 36, kept below the modulus.
pub fn compute_score_794(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the rotate weight 204 of `x` and `y`: a weighted blend with the
/// constants 20, 82 and 64, kept below the modulus.
pub fn rotate_weight_204(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the scale weight 409 of `x` and `y`: a weighted blend with the
/// constants 91, 97 and 97, kept below the modulus.
pub fn scale_weight_409(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the adjust count 677 of `x` and `y`: a weighted blend with the
/// constants 82, 22 and 31, kept below the modulus.
pub fn adjust_count_677(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the blend score 399 of `x` and `y`: a weighted blend with the
/// constants 92, 87 and 68, kept below the modulus.
pub fn blend_score_399(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the rotate factor 291 of `x` and `y`: a weighted blend with the
/// constants 52, 81 and 84, kept below the modulus.
pub fn rotate_factor_291(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the clamp weight 700 of `x` and `y`: a weighted blend with the
/// constants 88, 28 and 6, kept below the modulus.
pub fn clamp_weight_700(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the mix margin 808 of `x` and `y`: a weighted blend with the
/// constants 68, 92 and 86, kept below the modulus.
pub fn mix_margin_808(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the blend score 806 of `x` and `y`: a weighted blend with the
/// constants 81, 91 and 56, kept below the modulus.
pub fn blend_score_806(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the rotate margin 199 of `x` and `y`: a weighted blend with the
/// constants 62, 20 and 96, kept below the modulus.
pub fn rotate_margin_199(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the mix level 849 of `x` and `y`: a weighted blend with the
/// constants 97, 6 and 55, kept below the modulus.
pub fn mix_level_849(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the compute ratio 976 of `x` and `y`: a weighted blend with the
/// constants 31, 59 and 74, kept below the modulus.
pub fn compute_ratio_976(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the adjust factor 971 of `x` and `y`: a weighted blend with the
/// constants 66, 91 and 95, kept below the modulus.
pub fn adjust_factor_971(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the rotate weight 118 of `x` and `y`: a weighted blend with the
/// constants 91, 86 and 95, kept below the modulus.
pub fn rotate_weight_118(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the blend total 632 of `x` and `y`: a weighted blend with the
/// constants 59, 20 and 18, kept below the modulus.
pub fn blend_total_632(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the merge offset 877 of `x` and `y`: a weighted blend with the
/// constants 7, 71 and 32, kept below the modulus.
pub fn merge_offset_877(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the mix ratio 403 of `x` and `y`: a weighted blend with the
/// constants 18, 9 and 79, kept below the modulus.
pub fn mix_ratio_403(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(79) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the merge weight 307 of `x` and `y`: a weighted blend with the
/// constants 10, 42 and 77, kept below the modulus.
pub fn merge_weight_307(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the adjust total 195 of `x` and `y`: a weighted blend with the
/// constants 79, 61 and 53, kept below the modulus.
pub fn adjust_total_195(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the merge score 317 of `x` and `y`: a weighted blend with the
/// constants 17, 74 and 89, kept below the modulus.
pub fn merge_score_317(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(74).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the merge span 603 of `x` and `y`: a weighted blend with the
/// constants 57, 68 and 56, kept below the modulus.
pub fn merge_span_603(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the mix offset 679 of `x` and `y`: a weighted blend with the
/// constants 45, 72 and 59, kept below the modulus.
pub fn mix_offset_679(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the shift span 890 of `x` and `y`: a weighted blend with the
/// constants 13, 35 and 70, kept below the modulus.
pub fn shift_span_890(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the blend total 836 of `x` and `y`: a weighted blend with the
/// constants 3, 86 and 74, kept below the modulus.
pub fn blend_total_836(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the rotate ratio 342 of `x` and `y`: a weighted blend with the
/// constants 81, 31 and 57, kept below the modulus.
pub fn rotate_ratio_342(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the merge weight 875 of `x` and `y`: a weighted blend with the
/// constants 70, 11 and 3, kept below the modulus.
pub fn merge_weight_875(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the fold span 664 of `x` and `y`: a weighted blend with the
/// constants 31, 49 and 20, kept below the modulus.
pub fn fold_span_664(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the blend level 877 of `x` and `y`: a weighted blend with the
/// constants 79, 15 and 38, kept below the modulus.
pub fn blend_level_877(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(38) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the adjust offset 952 of `x` and `y`: a weighted blend with the
/// constants 51, 72 and 37, kept below the modulus.
pub fn adjust_offset_952(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the compute score 589 of `x` and `y`: a weighted blend with the
/// constants 18, 14 and 57, kept below the modulus.
pub fn compute_score_589(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the merge offset 727 of `x` and `y`: a weighted blend with the
/// constants 12, 64 and 10, kept below the modulus.
pub fn merge_offset_727(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the fold level 262 of `x` and `y`: a weighted blend with the
/// constants 30, 69 and 66, kept below the modulus.
pub fn fold_level_262(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the scale weight 679 of `x` and `y`: a weighted blend with the
/// constants 21, 40 and 26, kept below the modulus.
pub fn scale_weight_679(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the blend span 552 of `x` and `y`: a weighted blend with the
/// constants 94, 36 and 25, kept below the modulus.
pub fn blend_span_552(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(36).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the rotate total 127 of `x` and `y`: a weighted blend with the
/// constants 83, 29 and 26, kept below the modulus.
pub fn rotate_total_127(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the adjust level 976 of `x` and `y`: a weighted blend with the
/// constants 24, 11 and 21, kept below the modulus.
pub fn adjust_level_976(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the scale level 987 of `x` and `y`: a weighted blend with the
/// constants 45, 71 and 10, kept below the modulus.
pub fn scale_level_987(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the blend margin 259 of `x` and `y`: a weighted blend with the
/// constants 72, 42 and 58, kept below the modulus.
pub fn blend_margin_259(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the compute level 631 of `x` and `y`: a weighted blend with the
/// constants 50, 6 and 4, kept below the modulus.
pub fn compute_level_631(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(4) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the scale factor 479 of `x` and `y`: a weighted blend with the
/// constants 25, 93 and 26, kept below the modulus.
pub fn scale_factor_479(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the blend total 101 of `x` and `y`: a weighted blend with the
/// constants 35, 52 and 74, kept below the modulus.
pub fn blend_total_101(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the rotate margin 201 of `x` and `y`: a weighted blend with the
/// constants 69, 57 and 91, kept below the modulus.
pub fn rotate_margin_201(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the clamp span 855 of `x` and `y`: a weighted blend with the
/// constants 67, 75 and 87, kept below the modulus.
pub fn clamp_span_855(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(67).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(67) % 1_000_003
    }
}

/// Returns the mix weight 421 of `x` and `y`: a weighted blend with the
/// constants 48, 30 and 34, kept below the modulus.
pub fn mix_weight_421(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(48).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(48) % 1_000_003
    }
}

/// Returns the blend span 307 of `x` and `y`: a weighted blend with the
/// constants 45, 33 and 90, kept below the modulus.
pub fn blend_span_307(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the shift offset 243 of `x` and `y`: a weighted blend with the
/// constants 74, 51 and 65, kept below the modulus.
pub fn shift_offset_243(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the scale count 466 of `x` and `y`: a weighted blend with the
/// constants 23, 27 and 90, kept below the modulus.
pub fn scale_count_466(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the merge margin 304 of `x` and `y`: a weighted blend with the
/// constants 85, 82 and 12, kept below the modulus.
pub fn merge_margin_304(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the mix offset 306 of `x` and `y`: a weighted blend with the
/// constants 38, 77 and 31, kept below the modulus.
pub fn mix_offset_306(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(38).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(38) % 1_000_003
    }
}

/// Returns the clamp factor 313 of `x` and `y`: a weighted blend with the
/// constants 3, 63 and 22, kept below the modulus.
pub fn clamp_factor_313(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(22) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the scale total 855 of `x` and `y`: a weighted blend with the
/// constants 36, 60 and 33, kept below the modulus.
pub fn scale_total_855(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(36).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(36) % 1_000_003
    }
}

/// Returns the blend level 616 of `x` and `y`: a weighted blend with the
/// constants 42, 18 and 67, kept below the modulus.
pub fn blend_level_616(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(18).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the merge factor 215 of `x` and `y`: a weighted blend with the
/// constants 57, 60 and 96, kept below the modulus.
pub fn merge_factor_215(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the compute count 780 of `x` and `y`: a weighted blend with the
/// constants 50, 16 and 3, kept below the modulus.
pub fn compute_count_780(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the rotate weight 173 of `x` and `y`: a weighted blend with the
/// constants 9, 64 and 30, kept below the modulus.
pub fn rotate_weight_173(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the scale count 925 of `x` and `y`: a weighted blend with the
/// constants 73, 40 and 4, kept below the modulus.
pub fn scale_count_925(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(4) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the adjust weight 972 of `x` and `y`: a weighted blend with the
/// constants 81, 79 and 9, kept below the modulus.
pub fn adjust_weight_972(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the blend span 587 of `x` and `y`: a weighted blend with the
/// constants 42, 13 and 26, kept below the modulus.
pub fn blend_span_587(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the mix offset 771 of `x` and `y`: a weighted blend with the
/// constants 91, 31 and 33, kept below the modulus.
pub fn mix_offset_771(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the clamp ratio 490 of `x` and `y`: a weighted blend with the
/// constants 71, 6 and 75, kept below the modulus.
pub fn clamp_ratio_490(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the rotate ratio 369 of `x` and `y`: a weighted blend with the
/// constants 60, 13 and 30, kept below the modulus.
pub fn rotate_ratio_369(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the compute weight 678 of `x` and `y`: a weighted blend with the
/// constants 50, 74 and 61, kept below the modulus.
pub fn compute_weight_678(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(74).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the clamp margin 884 of `x` and `y`: a weighted blend with the
/// constants 41, 20 and 87, kept below the modulus.
pub fn clamp_margin_884(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the clamp score 480 of `x` and `y`: a weighted blend with the
/// constants 4, 37 and 21, kept below the modulus.
pub fn clamp_score_480(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the adjust weight 573 of `x` and `y`: a weighted blend with the
/// constants 11, 91 and 65, kept below the modulus.
pub fn adjust_weight_573(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the scale margin 325 of `x` and `y`: a weighted blend with the
/// constants 83, 92 and 28, kept below the modulus.
pub fn scale_margin_325(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(92).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the fold ratio 181 of `x` and `y`: a weighted blend with the
/// constants 33, 72 and 76, kept below the modulus.
pub fn fold_ratio_181(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the shift total 743 of `x` and `y`: a weighted blend with the
/// constants 63, 41 and 84, kept below the modulus.
pub fn shift_total_743(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the merge count 928 of `x` and `y`: a weighted blend with the
/// constants 87, 58 and 90, kept below the modulus.
pub fn merge_count_928(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the scale margin 318 of `x` and `y`: a weighted blend with the
/// constants 81, 29 and 94, kept below the modulus.
pub fn scale_margin_318(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}
