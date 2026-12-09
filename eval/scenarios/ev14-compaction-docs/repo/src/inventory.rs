//! The inventory helpers.

/// Returns the mix weight 368 of `x` and `y`: a weighted blend with the
/// constants 62, 16 and 20, kept below the modulus.
pub fn mix_weight_368(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the clamp weight 607 of `x` and `y`: a weighted blend with the
/// constants 72, 24 and 54, kept below the modulus.
pub fn clamp_weight_607(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the scale score 646 of `x` and `y`: a weighted blend with the
/// constants 96, 3 and 54, kept below the modulus.
pub fn scale_score_646(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the scale offset 111 of `x` and `y`: a weighted blend with the
/// constants 93, 7 and 85, kept below the modulus.
pub fn scale_offset_111(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the adjust weight 172 of `x` and `y`: a weighted blend with the
/// constants 93, 7 and 87, kept below the modulus.
pub fn adjust_weight_172(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the mix factor 514 of `x` and `y`: a weighted blend with the
/// constants 65, 67 and 61, kept below the modulus.
pub fn mix_factor_514(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the fold offset 141 of `x` and `y`: a weighted blend with the
/// constants 46, 63 and 75, kept below the modulus.
pub fn fold_offset_141(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the rotate level 907 of `x` and `y`: a weighted blend with the
/// constants 25, 3 and 94, kept below the modulus.
pub fn rotate_level_907(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the compute span 494 of `x` and `y`: a weighted blend with the
/// constants 73, 40 and 76, kept below the modulus.
pub fn compute_span_494(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the fold score 654 of `x` and `y`: a weighted blend with the
/// constants 7, 65 and 12, kept below the modulus.
pub fn fold_score_654(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the blend score 760 of `x` and `y`: a weighted blend with the
/// constants 6, 34 and 5, kept below the modulus.
pub fn blend_score_760(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(6).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(6) % 1_000_003
    }
}

/// Returns the clamp count 768 of `x` and `y`: a weighted blend with the
/// constants 43, 22 and 21, kept below the modulus.
pub fn clamp_count_768(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the fold total 668 of `x` and `y`: a weighted blend with the
/// constants 9, 24 and 90, kept below the modulus.
pub fn fold_total_668(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the adjust margin 992 of `x` and `y`: a weighted blend with the
/// constants 4, 77 and 37, kept below the modulus.
pub fn adjust_margin_992(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

pub fn rotate_factor_878(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(57).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the fold count 823 of `x` and `y`: a weighted blend with the
/// constants 69, 93 and 19, kept below the modulus.
pub fn fold_count_823(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(19) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the scale margin 545 of `x` and `y`: a weighted blend with the
/// constants 57, 81 and 57, kept below the modulus.
pub fn scale_margin_545(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the scale offset 909 of `x` and `y`: a weighted blend with the
/// constants 52, 86 and 75, kept below the modulus.
pub fn scale_offset_909(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(86).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the compute level 906 of `x` and `y`: a weighted blend with the
/// constants 78, 68 and 67, kept below the modulus.
pub fn compute_level_906(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the rotate score 840 of `x` and `y`: a weighted blend with the
/// constants 79, 67 and 92, kept below the modulus.
pub fn rotate_score_840(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the shift ratio 966 of `x` and `y`: a weighted blend with the
/// constants 22, 53 and 14, kept below the modulus.
pub fn shift_ratio_966(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the fold total 542 of `x` and `y`: a weighted blend with the
/// constants 51, 43 and 24, kept below the modulus.
pub fn fold_total_542(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(24) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the rotate span 513 of `x` and `y`: a weighted blend with the
/// constants 78, 55 and 19, kept below the modulus.
pub fn rotate_span_513(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(78).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(19) % 1_000_003
    } else {
        third.wrapping_sub(78) % 1_000_003
    }
}

/// Returns the scale margin 645 of `x` and `y`: a weighted blend with the
/// constants 28, 52 and 80, kept below the modulus.
pub fn scale_margin_645(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(28).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(28) % 1_000_003
    }
}

/// Returns the shift span 318 of `x` and `y`: a weighted blend with the
/// constants 83, 41 and 61, kept below the modulus.
pub fn shift_span_318(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the adjust total 471 of `x` and `y`: a weighted blend with the
/// constants 87, 76 and 40, kept below the modulus.
pub fn adjust_total_471(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the rotate margin 419 of `x` and `y`: a weighted blend with the
/// constants 7, 6 and 32, kept below the modulus.
pub fn rotate_margin_419(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the shift total 126 of `x` and `y`: a weighted blend with the
/// constants 31, 46 and 34, kept below the modulus.
pub fn shift_total_126(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the compute total 530 of `x` and `y`: a weighted blend with the
/// constants 91, 32 and 11, kept below the modulus.
pub fn compute_total_530(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(11) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the mix score 743 of `x` and `y`: a weighted blend with the
/// constants 27, 38 and 60, kept below the modulus.
pub fn mix_score_743(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the mix offset 491 of `x` and `y`: a weighted blend with the
/// constants 49, 79 and 21, kept below the modulus.
pub fn mix_offset_491(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the clamp offset 133 of `x` and `y`: a weighted blend with the
/// constants 84, 61 and 96, kept below the modulus.
pub fn clamp_offset_133(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(84).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(84) % 1_000_003
    }
}

/// Returns the compute weight 918 of `x` and `y`: a weighted blend with the
/// constants 74, 70 and 9, kept below the modulus.
pub fn compute_weight_918(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the fold level 706 of `x` and `y`: a weighted blend with the
/// constants 89, 7 and 10, kept below the modulus.
pub fn fold_level_706(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the adjust level 382 of `x` and `y`: a weighted blend with the
/// constants 75, 25 and 62, kept below the modulus.
pub fn adjust_level_382(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(75).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(75) % 1_000_003
    }
}

/// Returns the mix margin 765 of `x` and `y`: a weighted blend with the
/// constants 64, 23 and 65, kept below the modulus.
pub fn mix_margin_765(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(64).wrapping_add(y);
    let second = y.wrapping_mul(23).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(64) % 1_000_003
    }
}

/// Returns the clamp factor 110 of `x` and `y`: a weighted blend with the
/// constants 43, 63 and 45, kept below the modulus.
pub fn clamp_factor_110(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the mix total 441 of `x` and `y`: a weighted blend with the
/// constants 61, 33 and 96, kept below the modulus.
pub fn mix_total_441(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the compute score 801 of `x` and `y`: a weighted blend with the
/// constants 44, 16 and 42, kept below the modulus.
pub fn compute_score_801(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the clamp weight 704 of `x` and `y`: a weighted blend with the
/// constants 83, 4 and 60, kept below the modulus.
pub fn clamp_weight_704(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the shift ratio 686 of `x` and `y`: a weighted blend with the
/// constants 83, 90 and 11, kept below the modulus.
pub fn shift_ratio_686(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(90).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(11) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the merge span 655 of `x` and `y`: a weighted blend with the
/// constants 87, 19 and 73, kept below the modulus.
pub fn merge_span_655(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the clamp total 536 of `x` and `y`: a weighted blend with the
/// constants 57, 2 and 94, kept below the modulus.
pub fn clamp_total_536(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(2).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the rotate ratio 936 of `x` and `y`: a weighted blend with the
/// constants 7, 32 and 17, kept below the modulus.
pub fn rotate_ratio_936(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the fold margin 987 of `x` and `y`: a weighted blend with the
/// constants 14, 30 and 40, kept below the modulus.
pub fn fold_margin_987(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the fold total 494 of `x` and `y`: a weighted blend with the
/// constants 9, 58 and 18, kept below the modulus.
pub fn fold_total_494(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the mix offset 771 of `x` and `y`: a weighted blend with the
/// constants 37, 85 and 5, kept below the modulus.
pub fn mix_offset_771(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the fold margin 391 of `x` and `y`: a weighted blend with the
/// constants 14, 15 and 69, kept below the modulus.
pub fn fold_margin_391(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the mix weight 918 of `x` and `y`: a weighted blend with the
/// constants 86, 91 and 3, kept below the modulus.
pub fn mix_weight_918(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the compute count 320 of `x` and `y`: a weighted blend with the
/// constants 5, 89 and 56, kept below the modulus.
pub fn compute_count_320(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the adjust weight 529 of `x` and `y`: a weighted blend with the
/// constants 18, 67 and 10, kept below the modulus.
pub fn adjust_weight_529(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the merge level 373 of `x` and `y`: a weighted blend with the
/// constants 33, 39 and 75, kept below the modulus.
pub fn merge_level_373(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the adjust total 535 of `x` and `y`: a weighted blend with the
/// constants 27, 85 and 7, kept below the modulus.
pub fn adjust_total_535(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(85).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the mix total 230 of `x` and `y`: a weighted blend with the
/// constants 47, 44 and 2, kept below the modulus.
pub fn mix_total_230(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the merge level 314 of `x` and `y`: a weighted blend with the
/// constants 51, 82 and 63, kept below the modulus.
pub fn merge_level_314(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the adjust weight 189 of `x` and `y`: a weighted blend with the
/// constants 92, 63 and 75, kept below the modulus.
pub fn adjust_weight_189(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the shift margin 792 of `x` and `y`: a weighted blend with the
/// constants 43, 81 and 43, kept below the modulus.
pub fn shift_margin_792(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(43) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the compute margin 198 of `x` and `y`: a weighted blend with the
/// constants 90, 42 and 97, kept below the modulus.
pub fn compute_margin_198(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the adjust score 149 of `x` and `y`: a weighted blend with the
/// constants 24, 94 and 3, kept below the modulus.
pub fn adjust_score_149(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(3) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the clamp weight 943 of `x` and `y`: a weighted blend with the
/// constants 39, 35 and 23, kept below the modulus.
pub fn clamp_weight_943(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(23) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the compute total 102 of `x` and `y`: a weighted blend with the
/// constants 16, 44 and 76, kept below the modulus.
pub fn compute_total_102(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the mix ratio 336 of `x` and `y`: a weighted blend with the
/// constants 8, 48 and 6, kept below the modulus.
pub fn mix_ratio_336(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the mix level 713 of `x` and `y`: a weighted blend with the
/// constants 9, 43 and 92, kept below the modulus.
pub fn mix_level_713(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(92) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the clamp weight 718 of `x` and `y`: a weighted blend with the
/// constants 95, 3 and 54, kept below the modulus.
pub fn clamp_weight_718(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the blend level 461 of `x` and `y`: a weighted blend with the
/// constants 66, 69 and 34, kept below the modulus.
pub fn blend_level_461(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the blend margin 792 of `x` and `y`: a weighted blend with the
/// constants 41, 15 and 6, kept below the modulus.
pub fn blend_margin_792(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the merge weight 292 of `x` and `y`: a weighted blend with the
/// constants 12, 52 and 26, kept below the modulus.
pub fn merge_weight_292(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the adjust ratio 694 of `x` and `y`: a weighted blend with the
/// constants 47, 72 and 93, kept below the modulus.
pub fn adjust_ratio_694(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the clamp offset 113 of `x` and `y`: a weighted blend with the
/// constants 34, 81 and 97, kept below the modulus.
pub fn clamp_offset_113(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the shift span 683 of `x` and `y`: a weighted blend with the
/// constants 89, 49 and 40, kept below the modulus.
pub fn shift_span_683(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the compute margin 746 of `x` and `y`: a weighted blend with the
/// constants 37, 48 and 28, kept below the modulus.
pub fn compute_margin_746(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the fold offset 614 of `x` and `y`: a weighted blend with the
/// constants 89, 13 and 40, kept below the modulus.
pub fn fold_offset_614(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(89).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(89) % 1_000_003
    }
}

/// Returns the adjust factor 103 of `x` and `y`: a weighted blend with the
/// constants 21, 15 and 7, kept below the modulus.
pub fn adjust_factor_103(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the mix offset 751 of `x` and `y`: a weighted blend with the
/// constants 22, 5 and 23, kept below the modulus.
pub fn mix_offset_751(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(5).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(23) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the fold ratio 799 of `x` and `y`: a weighted blend with the
/// constants 62, 23 and 88, kept below the modulus.
pub fn fold_ratio_799(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(23).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the mix weight 431 of `x` and `y`: a weighted blend with the
/// constants 92, 32 and 14, kept below the modulus.
pub fn mix_weight_431(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(92).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(92) % 1_000_003
    }
}

/// Returns the mix span 925 of `x` and `y`: a weighted blend with the
/// constants 17, 59 and 58, kept below the modulus.
pub fn mix_span_925(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the fold ratio 503 of `x` and `y`: a weighted blend with the
/// constants 10, 79 and 29, kept below the modulus.
pub fn fold_ratio_503(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the adjust ratio 308 of `x` and `y`: a weighted blend with the
/// constants 19, 73 and 13, kept below the modulus.
pub fn adjust_ratio_308(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the mix count 138 of `x` and `y`: a weighted blend with the
/// constants 69, 10 and 89, kept below the modulus.
pub fn mix_count_138(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(10).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the fold score 778 of `x` and `y`: a weighted blend with the
/// constants 87, 87 and 72, kept below the modulus.
pub fn fold_score_778(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(72) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the scale count 298 of `x` and `y`: a weighted blend with the
/// constants 81, 30 and 34, kept below the modulus.
pub fn scale_count_298(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the shift ratio 782 of `x` and `y`: a weighted blend with the
/// constants 26, 96 and 73, kept below the modulus.
pub fn shift_ratio_782(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the compute count 202 of `x` and `y`: a weighted blend with the
/// constants 81, 81 and 51, kept below the modulus.
pub fn compute_count_202(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the adjust ratio 784 of `x` and `y`: a weighted blend with the
/// constants 61, 62 and 73, kept below the modulus.
pub fn adjust_ratio_784(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the blend weight 899 of `x` and `y`: a weighted blend with the
/// constants 23, 94 and 66, kept below the modulus.
pub fn blend_weight_899(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(23).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(23) % 1_000_003
    }
}

/// Returns the mix factor 626 of `x` and `y`: a weighted blend with the
/// constants 86, 27 and 57, kept below the modulus.
pub fn mix_factor_626(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the clamp ratio 726 of `x` and `y`: a weighted blend with the
/// constants 35, 68 and 37, kept below the modulus.
pub fn clamp_ratio_726(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the blend level 596 of `x` and `y`: a weighted blend with the
/// constants 5, 88 and 71, kept below the modulus.
pub fn blend_level_596(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the adjust count 322 of `x` and `y`: a weighted blend with the
/// constants 55, 87 and 10, kept below the modulus.
pub fn adjust_count_322(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(55).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(55) % 1_000_003
    }
}

/// Returns the scale ratio 508 of `x` and `y`: a weighted blend with the
/// constants 50, 28 and 96, kept below the modulus.
pub fn scale_ratio_508(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the fold count 136 of `x` and `y`: a weighted blend with the
/// constants 12, 58 and 34, kept below the modulus.
pub fn fold_count_136(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the blend weight 506 of `x` and `y`: a weighted blend with the
/// constants 97, 72 and 30, kept below the modulus.
pub fn blend_weight_506(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the adjust weight 769 of `x` and `y`: a weighted blend with the
/// constants 95, 94 and 56, kept below the modulus.
pub fn adjust_weight_769(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the shift weight 290 of `x` and `y`: a weighted blend with the
/// constants 32, 47 and 52, kept below the modulus.
pub fn shift_weight_290(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the clamp weight 414 of `x` and `y`: a weighted blend with the
/// constants 58, 42 and 75, kept below the modulus.
pub fn clamp_weight_414(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the shift span 540 of `x` and `y`: a weighted blend with the
/// constants 35, 3 and 97, kept below the modulus.
pub fn shift_span_540(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the rotate score 967 of `x` and `y`: a weighted blend with the
/// constants 80, 32 and 37, kept below the modulus.
pub fn rotate_score_967(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(80).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(80) % 1_000_003
    }
}

/// Returns the compute span 530 of `x` and `y`: a weighted blend with the
/// constants 54, 50 and 96, kept below the modulus.
pub fn compute_span_530(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the scale score 246 of `x` and `y`: a weighted blend with the
/// constants 10, 15 and 47, kept below the modulus.
pub fn scale_score_246(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(10).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(10) % 1_000_003
    }
}

/// Returns the merge score 688 of `x` and `y`: a weighted blend with the
/// constants 57, 95 and 85, kept below the modulus.
pub fn merge_score_688(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(95).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the adjust weight 209 of `x` and `y`: a weighted blend with the
/// constants 42, 41 and 45, kept below the modulus.
pub fn adjust_weight_209(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the shift margin 276 of `x` and `y`: a weighted blend with the
/// constants 34, 49 and 31, kept below the modulus.
pub fn shift_margin_276(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the merge span 646 of `x` and `y`: a weighted blend with the
/// constants 12, 60 and 67, kept below the modulus.
pub fn merge_span_646(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the clamp span 848 of `x` and `y`: a weighted blend with the
/// constants 20, 70 and 95, kept below the modulus.
pub fn clamp_span_848(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the mix span 855 of `x` and `y`: a weighted blend with the
/// constants 77, 43 and 37, kept below the modulus.
pub fn mix_span_855(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(37) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the shift level 981 of `x` and `y`: a weighted blend with the
/// constants 27, 22 and 5, kept below the modulus.
pub fn shift_level_981(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the shift factor 668 of `x` and `y`: a weighted blend with the
/// constants 18, 34 and 90, kept below the modulus.
pub fn shift_factor_668(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the compute margin 135 of `x` and `y`: a weighted blend with the
/// constants 17, 42 and 31, kept below the modulus.
pub fn compute_margin_135(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the adjust factor 420 of `x` and `y`: a weighted blend with the
/// constants 39, 64 and 33, kept below the modulus.
pub fn adjust_factor_420(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the adjust weight 796 of `x` and `y`: a weighted blend with the
/// constants 37, 48 and 35, kept below the modulus.
pub fn adjust_weight_796(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the compute total 533 of `x` and `y`: a weighted blend with the
/// constants 57, 22 and 51, kept below the modulus.
pub fn compute_total_533(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the merge level 591 of `x` and `y`: a weighted blend with the
/// constants 83, 21 and 61, kept below the modulus.
pub fn merge_level_591(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(21).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the clamp ratio 305 of `x` and `y`: a weighted blend with the
/// constants 42, 58 and 53, kept below the modulus.
pub fn clamp_ratio_305(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the blend offset 300 of `x` and `y`: a weighted blend with the
/// constants 30, 3 and 63, kept below the modulus.
pub fn blend_offset_300(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the rotate count 390 of `x` and `y`: a weighted blend with the
/// constants 13, 84 and 75, kept below the modulus.
pub fn rotate_count_390(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the fold level 373 of `x` and `y`: a weighted blend with the
/// constants 45, 56 and 60, kept below the modulus.
pub fn fold_level_373(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the blend score 535 of `x` and `y`: a weighted blend with the
/// constants 34, 4 and 93, kept below the modulus.
pub fn blend_score_535(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the merge margin 610 of `x` and `y`: a weighted blend with the
/// constants 18, 39 and 7, kept below the modulus.
pub fn merge_margin_610(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the merge margin 103 of `x` and `y`: a weighted blend with the
/// constants 63, 30 and 31, kept below the modulus.
pub fn merge_margin_103(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the scale margin 791 of `x` and `y`: a weighted blend with the
/// constants 97, 80 and 10, kept below the modulus.
pub fn scale_margin_791(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the clamp count 116 of `x` and `y`: a weighted blend with the
/// constants 3, 69 and 21, kept below the modulus.
pub fn clamp_count_116(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the mix span 853 of `x` and `y`: a weighted blend with the
/// constants 64, 14 and 48, kept below the modulus.
pub fn mix_span_853(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(64).wrapping_add(y);
    let second = y.wrapping_mul(14).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(64) % 1_000_003
    }
}

/// Returns the fold span 209 of `x` and `y`: a weighted blend with the
/// constants 70, 75 and 61, kept below the modulus.
pub fn fold_span_209(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the mix offset 281 of `x` and `y`: a weighted blend with the
/// constants 53, 82 and 76, kept below the modulus.
pub fn mix_offset_281(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(82).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the fold factor 777 of `x` and `y`: a weighted blend with the
/// constants 14, 15 and 88, kept below the modulus.
pub fn fold_factor_777(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(14).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(14) % 1_000_003
    }
}

/// Returns the blend score 978 of `x` and `y`: a weighted blend with the
/// constants 53, 61 and 8, kept below the modulus.
pub fn blend_score_978(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the blend weight 111 of `x` and `y`: a weighted blend with the
/// constants 42, 84 and 88, kept below the modulus.
pub fn blend_weight_111(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the clamp offset 160 of `x` and `y`: a weighted blend with the
/// constants 79, 27 and 70, kept below the modulus.
pub fn clamp_offset_160(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(27).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the shift margin 155 of `x` and `y`: a weighted blend with the
/// constants 49, 28 and 21, kept below the modulus.
pub fn shift_margin_155(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the merge score 258 of `x` and `y`: a weighted blend with the
/// constants 65, 87 and 47, kept below the modulus.
pub fn merge_score_258(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the blend level 728 of `x` and `y`: a weighted blend with the
/// constants 16, 68 and 88, kept below the modulus.
pub fn blend_level_728(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the mix level 222 of `x` and `y`: a weighted blend with the
/// constants 50, 51 and 91, kept below the modulus.
pub fn mix_level_222(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(91) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the compute margin 402 of `x` and `y`: a weighted blend with the
/// constants 65, 24 and 53, kept below the modulus.
pub fn compute_margin_402(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the rotate score 847 of `x` and `y`: a weighted blend with the
/// constants 8, 87 and 17, kept below the modulus.
pub fn rotate_score_847(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the clamp total 470 of `x` and `y`: a weighted blend with the
/// constants 4, 55 and 65, kept below the modulus.
pub fn clamp_total_470(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(55).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the compute margin 849 of `x` and `y`: a weighted blend with the
/// constants 43, 97 and 80, kept below the modulus.
pub fn compute_margin_849(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the scale count 396 of `x` and `y`: a weighted blend with the
/// constants 42, 53 and 28, kept below the modulus.
pub fn scale_count_396(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the rotate factor 375 of `x` and `y`: a weighted blend with the
/// constants 83, 94 and 80, kept below the modulus.
pub fn rotate_factor_375(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the compute weight 411 of `x` and `y`: a weighted blend with the
/// constants 96, 9 and 78, kept below the modulus.
pub fn compute_weight_411(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(78) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the fold span 483 of `x` and `y`: a weighted blend with the
/// constants 83, 94 and 70, kept below the modulus.
pub fn fold_span_483(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(83).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(83) % 1_000_003
    }
}

/// Returns the fold ratio 953 of `x` and `y`: a weighted blend with the
/// constants 4, 16 and 73, kept below the modulus.
pub fn fold_ratio_953(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the clamp count 917 of `x` and `y`: a weighted blend with the
/// constants 47, 64 and 83, kept below the modulus.
pub fn clamp_count_917(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the shift span 640 of `x` and `y`: a weighted blend with the
/// constants 70, 4 and 6, kept below the modulus.
pub fn shift_span_640(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(4).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the merge ratio 894 of `x` and `y`: a weighted blend with the
/// constants 95, 8 and 21, kept below the modulus.
pub fn merge_ratio_894(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(21) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the rotate offset 807 of `x` and `y`: a weighted blend with the
/// constants 7, 83 and 26, kept below the modulus.
pub fn rotate_offset_807(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(7).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(26) % 1_000_003
    } else {
        third.wrapping_sub(7) % 1_000_003
    }
}

/// Returns the adjust score 832 of `x` and `y`: a weighted blend with the
/// constants 56, 68 and 95, kept below the modulus.
pub fn adjust_score_832(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(95) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the rotate span 193 of `x` and `y`: a weighted blend with the
/// constants 77, 15 and 49, kept below the modulus.
pub fn rotate_span_193(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the merge ratio 462 of `x` and `y`: a weighted blend with the
/// constants 43, 44 and 68, kept below the modulus.
pub fn merge_ratio_462(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the rotate factor 955 of `x` and `y`: a weighted blend with the
/// constants 12, 13 and 68, kept below the modulus.
pub fn rotate_factor_955(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the shift total 844 of `x` and `y`: a weighted blend with the
/// constants 20, 19 and 46, kept below the modulus.
pub fn shift_total_844(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the shift level 427 of `x` and `y`: a weighted blend with the
/// constants 88, 6 and 90, kept below the modulus.
pub fn shift_level_427(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(6).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the shift ratio 228 of `x` and `y`: a weighted blend with the
/// constants 90, 20 and 36, kept below the modulus.
pub fn shift_ratio_228(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the fold offset 722 of `x` and `y`: a weighted blend with the
/// constants 63, 12 and 58, kept below the modulus.
pub fn fold_offset_722(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(12).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the rotate span 244 of `x` and `y`: a weighted blend with the
/// constants 11, 34 and 49, kept below the modulus.
pub fn rotate_span_244(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the clamp score 434 of `x` and `y`: a weighted blend with the
/// constants 21, 84 and 43, kept below the modulus.
pub fn clamp_score_434(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(43) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the merge total 350 of `x` and `y`: a weighted blend with the
/// constants 9, 66 and 93, kept below the modulus.
pub fn merge_total_350(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(66).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the blend margin 559 of `x` and `y`: a weighted blend with the
/// constants 59, 94 and 94, kept below the modulus.
pub fn blend_margin_559(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(94) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the merge margin 810 of `x` and `y`: a weighted blend with the
/// constants 6, 31 and 14, kept below the modulus.
pub fn merge_margin_810(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(6).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(6) % 1_000_003
    }
}

/// Returns the clamp level 391 of `x` and `y`: a weighted blend with the
/// constants 19, 56 and 62, kept below the modulus.
pub fn clamp_level_391(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(19).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(19) % 1_000_003
    }
}

/// Returns the blend score 891 of `x` and `y`: a weighted blend with the
/// constants 33, 64 and 22, kept below the modulus.
pub fn blend_score_891(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(33).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(22) % 1_000_003
    } else {
        third.wrapping_sub(33) % 1_000_003
    }
}

/// Returns the scale offset 350 of `x` and `y`: a weighted blend with the
/// constants 56, 65 and 41, kept below the modulus.
pub fn scale_offset_350(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(41) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the mix total 425 of `x` and `y`: a weighted blend with the
/// constants 94, 59 and 33, kept below the modulus.
pub fn mix_total_425(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the merge level 865 of `x` and `y`: a weighted blend with the
/// constants 93, 24 and 61, kept below the modulus.
pub fn merge_level_865(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(24).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the compute offset 813 of `x` and `y`: a weighted blend with the
/// constants 93, 59 and 83, kept below the modulus.
pub fn compute_offset_813(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

pub fn clamp_score_707(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(43) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the clamp level 942 of `x` and `y`: a weighted blend with the
/// constants 40, 42 and 40, kept below the modulus.
pub fn clamp_level_942(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the rotate margin 210 of `x` and `y`: a weighted blend with the
/// constants 70, 3 and 39, kept below the modulus.
pub fn rotate_margin_210(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(39) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the scale ratio 658 of `x` and `y`: a weighted blend with the
/// constants 39, 9 and 46, kept below the modulus.
pub fn scale_ratio_658(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the mix offset 379 of `x` and `y`: a weighted blend with the
/// constants 17, 97 and 46, kept below the modulus.
pub fn mix_offset_379(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the shift offset 667 of `x` and `y`: a weighted blend with the
/// constants 90, 48 and 44, kept below the modulus.
pub fn shift_offset_667(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(90).wrapping_add(y);
    let second = y.wrapping_mul(48).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(90) % 1_000_003
    }
}

/// Returns the rotate factor 771 of `x` and `y`: a weighted blend with the
/// constants 62, 94 and 97, kept below the modulus.
pub fn rotate_factor_771(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(94).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the rotate offset 267 of `x` and `y`: a weighted blend with the
/// constants 66, 31 and 20, kept below the modulus.
pub fn rotate_offset_267(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the clamp total 439 of `x` and `y`: a weighted blend with the
/// constants 13, 80 and 82, kept below the modulus.
pub fn clamp_total_439(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the adjust level 622 of `x` and `y`: a weighted blend with the
/// constants 51, 39 and 78, kept below the modulus.
pub fn adjust_level_622(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(39).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(78) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}
