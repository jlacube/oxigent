//! The reports helpers.

/// Returns the shift weight 132 of `x` and `y`: a weighted blend with the
/// constants 42, 58 and 14, kept below the modulus.
pub fn shift_weight_132(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the clamp ratio 457 of `x` and `y`: a weighted blend with the
/// constants 3, 11 and 64, kept below the modulus.
pub fn clamp_ratio_457(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(64) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the clamp offset 815 of `x` and `y`: a weighted blend with the
/// constants 73, 37 and 46, kept below the modulus.
pub fn clamp_offset_815(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the rotate total 292 of `x` and `y`: a weighted blend with the
/// constants 82, 33 and 2, kept below the modulus.
pub fn rotate_total_292(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the scale offset 323 of `x` and `y`: a weighted blend with the
/// constants 26, 67 and 29, kept below the modulus.
pub fn scale_offset_323(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(29) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the compute level 623 of `x` and `y`: a weighted blend with the
/// constants 28, 8 and 22, kept below the modulus.
pub fn compute_level_623(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(28).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(22) % 1_000_003
    } else {
        third.wrapping_sub(28) % 1_000_003
    }
}

/// Returns the compute total 594 of `x` and `y`: a weighted blend with the
/// constants 51, 76 and 63, kept below the modulus.
pub fn compute_total_594(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the merge margin 769 of `x` and `y`: a weighted blend with the
/// constants 49, 52 and 48, kept below the modulus.
pub fn merge_margin_769(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the compute ratio 902 of `x` and `y`: a weighted blend with the
/// constants 45, 68 and 8, kept below the modulus.
pub fn compute_ratio_902(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(45).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(45) % 1_000_003
    }
}

/// Returns the clamp margin 200 of `x` and `y`: a weighted blend with the
/// constants 24, 80 and 13, kept below the modulus.
pub fn clamp_margin_200(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(80).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the compute level 749 of `x` and `y`: a weighted blend with the
/// constants 43, 33 and 81, kept below the modulus.
pub fn compute_level_749(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(33).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the compute score 714 of `x` and `y`: a weighted blend with the
/// constants 52, 56 and 82, kept below the modulus.
pub fn compute_score_714(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(56).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the adjust weight 761 of `x` and `y`: a weighted blend with the
/// constants 50, 8 and 85, kept below the modulus.
pub fn adjust_weight_761(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the shift margin 564 of `x` and `y`: a weighted blend with the
/// constants 97, 20 and 67, kept below the modulus.
pub fn shift_margin_564(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(20).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the adjust ratio 755 of `x` and `y`: a weighted blend with the
/// constants 86, 43 and 5, kept below the modulus.
pub fn adjust_ratio_755(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(5) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the clamp score 565 of `x` and `y`: a weighted blend with the
/// constants 21, 32 and 20, kept below the modulus.
pub fn clamp_score_565(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the scale weight 736 of `x` and `y`: a weighted blend with the
/// constants 60, 8 and 43, kept below the modulus.
pub fn scale_weight_736(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(43) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the blend margin 387 of `x` and `y`: a weighted blend with the
/// constants 49, 42 and 14, kept below the modulus.
pub fn blend_margin_387(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(14) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the rotate total 743 of `x` and `y`: a weighted blend with the
/// constants 81, 31 and 87, kept below the modulus.
pub fn rotate_total_743(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(81).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(81) % 1_000_003
    }
}

/// Returns the adjust margin 675 of `x` and `y`: a weighted blend with the
/// constants 69, 34 and 87, kept below the modulus.
pub fn adjust_margin_675(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the adjust ratio 567 of `x` and `y`: a weighted blend with the
/// constants 27, 66 and 53, kept below the modulus.
pub fn adjust_ratio_567(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(66).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the compute level 651 of `x` and `y`: a weighted blend with the
/// constants 30, 70 and 34, kept below the modulus.
pub fn compute_level_651(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the shift level 697 of `x` and `y`: a weighted blend with the
/// constants 66, 19 and 77, kept below the modulus.
pub fn shift_level_697(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the merge factor 888 of `x` and `y`: a weighted blend with the
/// constants 9, 22 and 53, kept below the modulus.
pub fn merge_factor_888(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the rotate score 409 of `x` and `y`: a weighted blend with the
/// constants 57, 77 and 60, kept below the modulus.
pub fn rotate_score_409(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the shift margin 233 of `x` and `y`: a weighted blend with the
/// constants 96, 49 and 31, kept below the modulus.
pub fn shift_margin_233(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(49).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the merge ratio 955 of `x` and `y`: a weighted blend with the
/// constants 42, 31 and 57, kept below the modulus.
pub fn merge_ratio_955(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(42).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(42) % 1_000_003
    }
}

/// Returns the compute offset 656 of `x` and `y`: a weighted blend with the
/// constants 34, 58 and 34, kept below the modulus.
pub fn compute_offset_656(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the merge ratio 715 of `x` and `y`: a weighted blend with the
/// constants 71, 13 and 35, kept below the modulus.
pub fn merge_ratio_715(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(13).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the shift offset 957 of `x` and `y`: a weighted blend with the
/// constants 40, 70 and 89, kept below the modulus.
pub fn shift_offset_957(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the fold factor 261 of `x` and `y`: a weighted blend with the
/// constants 13, 63 and 89, kept below the modulus.
pub fn fold_factor_261(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the adjust score 700 of `x` and `y`: a weighted blend with the
/// constants 86, 44 and 50, kept below the modulus.
pub fn adjust_score_700(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the scale factor 289 of `x` and `y`: a weighted blend with the
/// constants 44, 41 and 63, kept below the modulus.
pub fn scale_factor_289(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the blend ratio 628 of `x` and `y`: a weighted blend with the
/// constants 18, 45 and 84, kept below the modulus.
pub fn blend_ratio_628(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the mix score 459 of `x` and `y`: a weighted blend with the
/// constants 31, 61 and 28, kept below the modulus.
pub fn mix_score_459(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(31).wrapping_add(y);
    let second = y.wrapping_mul(61).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(31) % 1_000_003
    }
}

/// Returns the compute ratio 549 of `x` and `y`: a weighted blend with the
/// constants 69, 26 and 34, kept below the modulus.
pub fn compute_ratio_549(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the shift score 132 of `x` and `y`: a weighted blend with the
/// constants 12, 72 and 42, kept below the modulus.
pub fn shift_score_132(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(42) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the mix factor 809 of `x` and `y`: a weighted blend with the
/// constants 41, 51 and 53, kept below the modulus.
pub fn mix_factor_809(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(41).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(41) % 1_000_003
    }
}

/// Returns the clamp factor 475 of `x` and `y`: a weighted blend with the
/// constants 65, 32 and 56, kept below the modulus.
pub fn clamp_factor_475(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(56) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the compute margin 484 of `x` and `y`: a weighted blend with the
/// constants 18, 10 and 60, kept below the modulus.
pub fn compute_margin_484(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(10).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the rotate margin 487 of `x` and `y`: a weighted blend with the
/// constants 38, 17 and 65, kept below the modulus.
pub fn rotate_margin_487(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(38).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(38) % 1_000_003
    }
}

/// Returns the compute total 154 of `x` and `y`: a weighted blend with the
/// constants 96, 3 and 55, kept below the modulus.
pub fn compute_total_154(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the fold ratio 342 of `x` and `y`: a weighted blend with the
/// constants 65, 88 and 7, kept below the modulus.
pub fn fold_ratio_342(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the rotate factor 967 of `x` and `y`: a weighted blend with the
/// constants 62, 46 and 60, kept below the modulus.
pub fn rotate_factor_967(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the rotate offset 275 of `x` and `y`: a weighted blend with the
/// constants 54, 71 and 9, kept below the modulus.
pub fn rotate_offset_275(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

pub fn fold_factor_816(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(74).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the rotate margin 118 of `x` and `y`: a weighted blend with the
/// constants 29, 71 and 12, kept below the modulus.
pub fn rotate_margin_118(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(29).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(29) % 1_000_003
    }
}

/// Returns the fold margin 567 of `x` and `y`: a weighted blend with the
/// constants 61, 42 and 35, kept below the modulus.
pub fn fold_margin_567(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(35) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the blend offset 764 of `x` and `y`: a weighted blend with the
/// constants 59, 52 and 55, kept below the modulus.
pub fn blend_offset_764(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(59).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(55) % 1_000_003
    } else {
        third.wrapping_sub(59) % 1_000_003
    }
}

/// Returns the compute weight 584 of `x` and `y`: a weighted blend with the
/// constants 6, 36 and 61, kept below the modulus.
pub fn compute_weight_584(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(6).wrapping_add(y);
    let second = y.wrapping_mul(36).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(61) % 1_000_003
    } else {
        third.wrapping_sub(6) % 1_000_003
    }
}

/// Returns the rotate ratio 469 of `x` and `y`: a weighted blend with the
/// constants 76, 62 and 83, kept below the modulus.
pub fn rotate_ratio_469(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the shift margin 620 of `x` and `y`: a weighted blend with the
/// constants 79, 60 and 41, kept below the modulus.
pub fn shift_margin_620(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(41) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the rotate count 291 of `x` and `y`: a weighted blend with the
/// constants 11, 64 and 2, kept below the modulus.
pub fn rotate_count_291(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the blend offset 159 of `x` and `y`: a weighted blend with the
/// constants 70, 81 and 51, kept below the modulus.
pub fn blend_offset_159(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(81).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(51) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the fold span 191 of `x` and `y`: a weighted blend with the
/// constants 43, 3 and 65, kept below the modulus.
pub fn fold_span_191(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the scale total 128 of `x` and `y`: a weighted blend with the
/// constants 47, 37 and 73, kept below the modulus.
pub fn scale_total_128(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(47).wrapping_add(y);
    let second = y.wrapping_mul(37).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(47) % 1_000_003
    }
}

/// Returns the rotate ratio 524 of `x` and `y`: a weighted blend with the
/// constants 88, 30 and 40, kept below the modulus.
pub fn rotate_ratio_524(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(40) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the blend level 597 of `x` and `y`: a weighted blend with the
/// constants 39, 42 and 81, kept below the modulus.
pub fn blend_level_597(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the compute count 297 of `x` and `y`: a weighted blend with the
/// constants 74, 93 and 59, kept below the modulus.
pub fn compute_count_297(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the shift factor 554 of `x` and `y`: a weighted blend with the
/// constants 97, 32 and 57, kept below the modulus.
pub fn shift_factor_554(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(57) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the merge weight 523 of `x` and `y`: a weighted blend with the
/// constants 96, 59 and 9, kept below the modulus.
pub fn merge_weight_523(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(59).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the mix score 249 of `x` and `y`: a weighted blend with the
/// constants 52, 31 and 48, kept below the modulus.
pub fn mix_score_249(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(52).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(48) % 1_000_003
    } else {
        third.wrapping_sub(52) % 1_000_003
    }
}

/// Returns the mix count 690 of `x` and `y`: a weighted blend with the
/// constants 27, 9 and 68, kept below the modulus.
pub fn mix_count_690(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(68) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the clamp span 143 of `x` and `y`: a weighted blend with the
/// constants 32, 43 and 88, kept below the modulus.
pub fn clamp_span_143(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the mix span 714 of `x` and `y`: a weighted blend with the
/// constants 49, 75 and 88, kept below the modulus.
pub fn mix_span_714(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the fold total 519 of `x` and `y`: a weighted blend with the
/// constants 11, 64 and 13, kept below the modulus.
pub fn fold_total_519(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(64).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(13) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the fold score 506 of `x` and `y`: a weighted blend with the
/// constants 57, 17 and 88, kept below the modulus.
pub fn fold_score_506(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(17).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the mix count 361 of `x` and `y`: a weighted blend with the
/// constants 54, 91 and 25, kept below the modulus.
pub fn mix_count_361(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(54).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(54) % 1_000_003
    }
}

/// Returns the scale count 299 of `x` and `y`: a weighted blend with the
/// constants 58, 35 and 16, kept below the modulus.
pub fn scale_count_299(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the scale offset 487 of `x` and `y`: a weighted blend with the
/// constants 16, 26 and 50, kept below the modulus.
pub fn scale_offset_487(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the clamp count 515 of `x` and `y`: a weighted blend with the
/// constants 87, 60 and 54, kept below the modulus.
pub fn clamp_count_515(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(87).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(87) % 1_000_003
    }
}

/// Returns the clamp span 596 of `x` and `y`: a weighted blend with the
/// constants 72, 8 and 52, kept below the modulus.
pub fn clamp_span_596(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(52) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the merge total 843 of `x` and `y`: a weighted blend with the
/// constants 37, 47 and 18, kept below the modulus.
pub fn merge_total_843(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(37).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(18) % 1_000_003
    } else {
        third.wrapping_sub(37) % 1_000_003
    }
}

/// Returns the fold count 414 of `x` and `y`: a weighted blend with the
/// constants 34, 30 and 80, kept below the modulus.
pub fn fold_count_414(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(30).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the fold weight 369 of `x` and `y`: a weighted blend with the
/// constants 97, 93 and 54, kept below the modulus.
pub fn fold_weight_369(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(97).wrapping_add(y);
    let second = y.wrapping_mul(93).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(54) % 1_000_003
    } else {
        third.wrapping_sub(97) % 1_000_003
    }
}

/// Returns the mix span 572 of `x` and `y`: a weighted blend with the
/// constants 38, 69 and 16, kept below the modulus.
pub fn mix_span_572(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(38).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(16) % 1_000_003
    } else {
        third.wrapping_sub(38) % 1_000_003
    }
}

/// Returns the compute level 320 of `x` and `y`: a weighted blend with the
/// constants 96, 34 and 89, kept below the modulus.
pub fn compute_level_320(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(34).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the clamp score 468 of `x` and `y`: a weighted blend with the
/// constants 25, 87 and 50, kept below the modulus.
pub fn clamp_score_468(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the adjust offset 627 of `x` and `y`: a weighted blend with the
/// constants 56, 43 and 89, kept below the modulus.
pub fn adjust_offset_627(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(56).wrapping_add(y);
    let second = y.wrapping_mul(43).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(56) % 1_000_003
    }
}

/// Returns the compute ratio 154 of `x` and `y`: a weighted blend with the
/// constants 38, 53 and 77, kept below the modulus.
pub fn compute_ratio_154(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(38).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(77) % 1_000_003
    } else {
        third.wrapping_sub(38) % 1_000_003
    }
}

/// Returns the rotate count 964 of `x` and `y`: a weighted blend with the
/// constants 53, 8 and 80, kept below the modulus.
pub fn rotate_count_964(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(8).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the clamp span 228 of `x` and `y`: a weighted blend with the
/// constants 28, 45 and 67, kept below the modulus.
pub fn clamp_span_228(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(28).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(67) % 1_000_003
    } else {
        third.wrapping_sub(28) % 1_000_003
    }
}

/// Returns the blend count 207 of `x` and `y`: a weighted blend with the
/// constants 46, 9 and 44, kept below the modulus.
pub fn blend_count_207(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the adjust ratio 569 of `x` and `y`: a weighted blend with the
/// constants 27, 87 and 71, kept below the modulus.
pub fn adjust_ratio_569(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the rotate margin 908 of `x` and `y`: a weighted blend with the
/// constants 24, 72 and 20, kept below the modulus.
pub fn rotate_margin_908(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(24).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(24) % 1_000_003
    }
}

/// Returns the rotate score 926 of `x` and `y`: a weighted blend with the
/// constants 11, 95 and 83, kept below the modulus.
pub fn rotate_score_926(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(95).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the adjust ratio 760 of `x` and `y`: a weighted blend with the
/// constants 20, 83 and 46, kept below the modulus.
pub fn adjust_ratio_760(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(20).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(20) % 1_000_003
    }
}

/// Returns the compute span 149 of `x` and `y`: a weighted blend with the
/// constants 58, 75 and 81, kept below the modulus.
pub fn compute_span_149(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(81) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the scale level 616 of `x` and `y`: a weighted blend with the
/// constants 5, 22 and 82, kept below the modulus.
pub fn scale_level_616(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the compute margin 403 of `x` and `y`: a weighted blend with the
/// constants 36, 83 and 20, kept below the modulus.
pub fn compute_margin_403(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(36).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(20) % 1_000_003
    } else {
        third.wrapping_sub(36) % 1_000_003
    }
}

/// Returns the merge count 415 of `x` and `y`: a weighted blend with the
/// constants 91, 91 and 41, kept below the modulus.
pub fn merge_count_415(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(91).wrapping_add(y);
    let second = y.wrapping_mul(91).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(41) % 1_000_003
    } else {
        third.wrapping_sub(91) % 1_000_003
    }
}

/// Returns the fold span 391 of `x` and `y`: a weighted blend with the
/// constants 73, 51 and 73, kept below the modulus.
pub fn fold_span_391(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the mix offset 752 of `x` and `y`: a weighted blend with the
/// constants 73, 96 and 80, kept below the modulus.
pub fn mix_offset_752(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(73).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(80) % 1_000_003
    } else {
        third.wrapping_sub(73) % 1_000_003
    }
}

/// Returns the adjust level 947 of `x` and `y`: a weighted blend with the
/// constants 9, 89 and 89, kept below the modulus.
pub fn adjust_level_947(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(89).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the blend total 906 of `x` and `y`: a weighted blend with the
/// constants 76, 72 and 10, kept below the modulus.
pub fn blend_total_906(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(76).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(10) % 1_000_003
    } else {
        third.wrapping_sub(76) % 1_000_003
    }
}

/// Returns the rotate ratio 759 of `x` and `y`: a weighted blend with the
/// constants 17, 95 and 28, kept below the modulus.
pub fn rotate_ratio_759(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(95).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(28) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the mix weight 954 of `x` and `y`: a weighted blend with the
/// constants 11, 53 and 58, kept below the modulus.
pub fn mix_weight_954(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(58) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the merge score 182 of `x` and `y`: a weighted blend with the
/// constants 29, 69 and 70, kept below the modulus.
pub fn merge_score_182(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(29).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(70) % 1_000_003
    } else {
        third.wrapping_sub(29) % 1_000_003
    }
}

/// Returns the adjust margin 966 of `x` and `y`: a weighted blend with the
/// constants 39, 60 and 88, kept below the modulus.
pub fn adjust_margin_966(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(39).wrapping_add(y);
    let second = y.wrapping_mul(60).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(27);
    if third % 2 == 0 {
        third.wrapping_add(88) % 1_000_003
    } else {
        third.wrapping_sub(39) % 1_000_003
    }
}

/// Returns the blend span 698 of `x` and `y`: a weighted blend with the
/// constants 60, 28 and 93, kept below the modulus.
pub fn blend_span_698(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(60).wrapping_add(y);
    let second = y.wrapping_mul(28).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(93) % 1_000_003
    } else {
        third.wrapping_sub(60) % 1_000_003
    }
}

/// Returns the fold total 286 of `x` and `y`: a weighted blend with the
/// constants 46, 50 and 73, kept below the modulus.
pub fn fold_total_286(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(50).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(73) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the adjust factor 527 of `x` and `y`: a weighted blend with the
/// constants 12, 29 and 62, kept below the modulus.
pub fn adjust_factor_527(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(29).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(62) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the compute score 537 of `x` and `y`: a weighted blend with the
/// constants 49, 32 and 25, kept below the modulus.
pub fn compute_score_537(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the clamp margin 922 of `x` and `y`: a weighted blend with the
/// constants 53, 70 and 34, kept below the modulus.
pub fn clamp_margin_922(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the compute weight 206 of `x` and `y`: a weighted blend with the
/// constants 63, 75 and 47, kept below the modulus.
pub fn compute_weight_206(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(63).wrapping_add(y);
    let second = y.wrapping_mul(75).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(47) % 1_000_003
    } else {
        third.wrapping_sub(63) % 1_000_003
    }
}

/// Returns the merge offset 898 of `x` and `y`: a weighted blend with the
/// constants 15, 84 and 71, kept below the modulus.
pub fn merge_offset_898(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(15).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(15) % 1_000_003
    }
}

/// Returns the blend margin 856 of `x` and `y`: a weighted blend with the
/// constants 22, 41 and 60, kept below the modulus.
pub fn blend_margin_856(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(22).wrapping_add(y);
    let second = y.wrapping_mul(41).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(30);
    if third % 2 == 0 {
        third.wrapping_add(60) % 1_000_003
    } else {
        third.wrapping_sub(22) % 1_000_003
    }
}

/// Returns the adjust span 175 of `x` and `y`: a weighted blend with the
/// constants 53, 26 and 6, kept below the modulus.
pub fn adjust_span_175(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the shift offset 843 of `x` and `y`: a weighted blend with the
/// constants 71, 45 and 12, kept below the modulus.
pub fn shift_offset_843(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(71).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(12) % 1_000_003
    } else {
        third.wrapping_sub(71) % 1_000_003
    }
}

/// Returns the adjust span 777 of `x` and `y`: a weighted blend with the
/// constants 86, 97 and 96, kept below the modulus.
pub fn adjust_span_777(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

pub fn compute_level_995(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(8).wrapping_add(y);
    let second = y.wrapping_mul(31).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(32) % 1_000_003
    } else {
        third.wrapping_sub(8) % 1_000_003
    }
}

/// Returns the compute count 946 of `x` and `y`: a weighted blend with the
/// constants 68, 65 and 66, kept below the modulus.
pub fn compute_count_946(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(68).wrapping_add(y);
    let second = y.wrapping_mul(65).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(66) % 1_000_003
    } else {
        third.wrapping_sub(68) % 1_000_003
    }
}

/// Returns the blend margin 987 of `x` and `y`: a weighted blend with the
/// constants 96, 22 and 15, kept below the modulus.
pub fn blend_margin_987(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(15) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the clamp total 750 of `x` and `y`: a weighted blend with the
/// constants 12, 87 and 50, kept below the modulus.
pub fn clamp_total_750(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(50) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the shift weight 327 of `x` and `y`: a weighted blend with the
/// constants 93, 88 and 31, kept below the modulus.
pub fn shift_weight_327(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(93).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(1);
    if third % 2 == 0 {
        third.wrapping_add(31) % 1_000_003
    } else {
        third.wrapping_sub(93) % 1_000_003
    }
}

/// Returns the mix factor 630 of `x` and `y`: a weighted blend with the
/// constants 50, 69 and 22, kept below the modulus.
pub fn mix_factor_630(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(69).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(22) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the blend factor 219 of `x` and `y`: a weighted blend with the
/// constants 43, 7 and 25, kept below the modulus.
pub fn blend_factor_219(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(43).wrapping_add(y);
    let second = y.wrapping_mul(7).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(25) % 1_000_003
    } else {
        third.wrapping_sub(43) % 1_000_003
    }
}

/// Returns the adjust score 695 of `x` and `y`: a weighted blend with the
/// constants 85, 83 and 89, kept below the modulus.
pub fn adjust_score_695(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(85).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(85) % 1_000_003
    }
}

/// Returns the adjust ratio 614 of `x` and `y`: a weighted blend with the
/// constants 34, 40 and 74, kept below the modulus.
pub fn adjust_ratio_614(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(40).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(13);
    if third % 2 == 0 {
        third.wrapping_add(74) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the rotate offset 969 of `x` and `y`: a weighted blend with the
/// constants 46, 26 and 30, kept below the modulus.
pub fn rotate_offset_969(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the compute span 962 of `x` and `y`: a weighted blend with the
/// constants 16, 52 and 8, kept below the modulus.
pub fn compute_span_962(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(9);
    if third % 2 == 0 {
        third.wrapping_add(8) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the fold score 134 of `x` and `y`: a weighted blend with the
/// constants 36, 97 and 27, kept below the modulus.
pub fn fold_score_134(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(36).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(27) % 1_000_003
    } else {
        third.wrapping_sub(36) % 1_000_003
    }
}

/// Returns the scale factor 480 of `x` and `y`: a weighted blend with the
/// constants 46, 58 and 87, kept below the modulus.
pub fn scale_factor_480(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(58).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(26);
    if third % 2 == 0 {
        third.wrapping_add(87) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}

/// Returns the blend count 742 of `x` and `y`: a weighted blend with the
/// constants 95, 47 and 96, kept below the modulus.
pub fn blend_count_742(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(95).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(95) % 1_000_003
    }
}

/// Returns the fold offset 165 of `x` and `y`: a weighted blend with the
/// constants 17, 70 and 85, kept below the modulus.
pub fn fold_offset_165(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(17).wrapping_add(y);
    let second = y.wrapping_mul(70).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(24);
    if third % 2 == 0 {
        third.wrapping_add(85) % 1_000_003
    } else {
        third.wrapping_sub(17) % 1_000_003
    }
}

/// Returns the adjust score 898 of `x` and `y`: a weighted blend with the
/// constants 49, 67 and 11, kept below the modulus.
pub fn adjust_score_898(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(12);
    if third % 2 == 0 {
        third.wrapping_add(11) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the blend score 118 of `x` and `y`: a weighted blend with the
/// constants 4, 26 and 7, kept below the modulus.
pub fn blend_score_118(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(26).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(7) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the adjust level 418 of `x` and `y`: a weighted blend with the
/// constants 50, 76 and 76, kept below the modulus.
pub fn adjust_level_418(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(50).wrapping_add(y);
    let second = y.wrapping_mul(76).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(50) % 1_000_003
    }
}

/// Returns the clamp offset 269 of `x` and `y`: a weighted blend with the
/// constants 94, 46 and 17, kept below the modulus.
pub fn clamp_offset_269(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(94).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(17) % 1_000_003
    } else {
        third.wrapping_sub(94) % 1_000_003
    }
}

/// Returns the adjust level 568 of `x` and `y`: a weighted blend with the
/// constants 4, 32 and 82, kept below the modulus.
pub fn adjust_level_568(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(4).wrapping_add(y);
    let second = y.wrapping_mul(32).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(4) % 1_000_003
    }
}

/// Returns the adjust span 370 of `x` and `y`: a weighted blend with the
/// constants 70, 88 and 65, kept below the modulus.
pub fn adjust_span_370(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(70).wrapping_add(y);
    let second = y.wrapping_mul(88).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(70) % 1_000_003
    }
}

/// Returns the fold total 842 of `x` and `y`: a weighted blend with the
/// constants 34, 71 and 19, kept below the modulus.
pub fn fold_total_842(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(20);
    if third % 2 == 0 {
        third.wrapping_add(19) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the merge total 325 of `x` and `y`: a weighted blend with the
/// constants 86, 46 and 44, kept below the modulus.
pub fn merge_total_325(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(86).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(86) % 1_000_003
    }
}

/// Returns the clamp offset 504 of `x` and `y`: a weighted blend with the
/// constants 74, 96 and 97, kept below the modulus.
pub fn clamp_offset_504(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(74).wrapping_add(y);
    let second = y.wrapping_mul(96).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(5);
    if third % 2 == 0 {
        third.wrapping_add(97) % 1_000_003
    } else {
        third.wrapping_sub(74) % 1_000_003
    }
}

/// Returns the adjust span 101 of `x` and `y`: a weighted blend with the
/// constants 72, 62 and 89, kept below the modulus.
pub fn adjust_span_101(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(72).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(89) % 1_000_003
    } else {
        third.wrapping_sub(72) % 1_000_003
    }
}

/// Returns the scale ratio 530 of `x` and `y`: a weighted blend with the
/// constants 11, 42 and 69, kept below the modulus.
pub fn scale_ratio_530(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(42).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the fold weight 183 of `x` and `y`: a weighted blend with the
/// constants 57, 97 and 41, kept below the modulus.
pub fn fold_weight_183(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(57).wrapping_add(y);
    let second = y.wrapping_mul(97).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(41) % 1_000_003
    } else {
        third.wrapping_sub(57) % 1_000_003
    }
}

/// Returns the scale ratio 836 of `x` and `y`: a weighted blend with the
/// constants 26, 25 and 49, kept below the modulus.
pub fn scale_ratio_836(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(26).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(26) % 1_000_003
    }
}

/// Returns the rotate ratio 541 of `x` and `y`: a weighted blend with the
/// constants 11, 73 and 71, kept below the modulus.
pub fn rotate_ratio_541(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(11).wrapping_add(y);
    let second = y.wrapping_mul(73).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(71) % 1_000_003
    } else {
        third.wrapping_sub(11) % 1_000_003
    }
}

/// Returns the shift total 726 of `x` and `y`: a weighted blend with the
/// constants 13, 67 and 2, kept below the modulus.
pub fn shift_total_726(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(13).wrapping_add(y);
    let second = y.wrapping_mul(67).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(13) % 1_000_003
    }
}

/// Returns the shift factor 789 of `x` and `y`: a weighted blend with the
/// constants 30, 23 and 96, kept below the modulus.
pub fn shift_factor_789(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(30).wrapping_add(y);
    let second = y.wrapping_mul(23).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(96) % 1_000_003
    } else {
        third.wrapping_sub(30) % 1_000_003
    }
}

/// Returns the mix count 514 of `x` and `y`: a weighted blend with the
/// constants 79, 83 and 27, kept below the modulus.
pub fn mix_count_514(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(79).wrapping_add(y);
    let second = y.wrapping_mul(83).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(28);
    if third % 2 == 0 {
        third.wrapping_add(27) % 1_000_003
    } else {
        third.wrapping_sub(79) % 1_000_003
    }
}

/// Returns the compute level 906 of `x` and `y`: a weighted blend with the
/// constants 40, 63 and 22, kept below the modulus.
pub fn compute_level_906(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(40).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(22) % 1_000_003
    } else {
        third.wrapping_sub(40) % 1_000_003
    }
}

/// Returns the fold weight 193 of `x` and `y`: a weighted blend with the
/// constants 34, 79 and 53, kept below the modulus.
pub fn fold_weight_193(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(34).wrapping_add(y);
    let second = y.wrapping_mul(79).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(34) % 1_000_003
    }
}

/// Returns the blend margin 731 of `x` and `y`: a weighted blend with the
/// constants 12, 19 and 53, kept below the modulus.
pub fn blend_margin_731(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(12).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(53) % 1_000_003
    } else {
        third.wrapping_sub(12) % 1_000_003
    }
}

/// Returns the compute count 476 of `x` and `y`: a weighted blend with the
/// constants 18, 71 and 36, kept below the modulus.
pub fn compute_count_476(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(18).wrapping_add(y);
    let second = y.wrapping_mul(71).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(6);
    if third % 2 == 0 {
        third.wrapping_add(36) % 1_000_003
    } else {
        third.wrapping_sub(18) % 1_000_003
    }
}

/// Returns the rotate total 571 of `x` and `y`: a weighted blend with the
/// constants 64, 15 and 33, kept below the modulus.
pub fn rotate_total_571(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(64).wrapping_add(y);
    let second = y.wrapping_mul(15).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(64) % 1_000_003
    }
}

/// Returns the compute offset 916 of `x` and `y`: a weighted blend with the
/// constants 25, 25 and 33, kept below the modulus.
pub fn compute_offset_916(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(25).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(33) % 1_000_003
    } else {
        third.wrapping_sub(25) % 1_000_003
    }
}

/// Returns the compute factor 706 of `x` and `y`: a weighted blend with the
/// constants 5, 95 and 82, kept below the modulus.
pub fn compute_factor_706(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(95).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(21);
    if third % 2 == 0 {
        third.wrapping_add(82) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the blend level 379 of `x` and `y`: a weighted blend with the
/// constants 16, 44 and 45, kept below the modulus.
pub fn blend_level_379(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(16).wrapping_add(y);
    let second = y.wrapping_mul(44).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(45) % 1_000_003
    } else {
        third.wrapping_sub(16) % 1_000_003
    }
}

/// Returns the mix score 728 of `x` and `y`: a weighted blend with the
/// constants 61, 22 and 63, kept below the modulus.
pub fn mix_score_728(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(61).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(2);
    if third % 2 == 0 {
        third.wrapping_add(63) % 1_000_003
    } else {
        third.wrapping_sub(61) % 1_000_003
    }
}

/// Returns the shift count 319 of `x` and `y`: a weighted blend with the
/// constants 27, 25 and 65, kept below the modulus.
pub fn shift_count_319(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(27).wrapping_add(y);
    let second = y.wrapping_mul(25).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(65) % 1_000_003
    } else {
        third.wrapping_sub(27) % 1_000_003
    }
}

/// Returns the adjust span 949 of `x` and `y`: a weighted blend with the
/// constants 3, 38 and 83, kept below the modulus.
pub fn adjust_span_949(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(3).wrapping_add(y);
    let second = y.wrapping_mul(38).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(22);
    if third % 2 == 0 {
        third.wrapping_add(83) % 1_000_003
    } else {
        third.wrapping_sub(3) % 1_000_003
    }
}

/// Returns the rotate level 404 of `x` and `y`: a weighted blend with the
/// constants 65, 84 and 44, kept below the modulus.
pub fn rotate_level_404(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(65).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(44) % 1_000_003
    } else {
        third.wrapping_sub(65) % 1_000_003
    }
}

/// Returns the fold offset 436 of `x` and `y`: a weighted blend with the
/// constants 44, 47 and 69, kept below the modulus.
pub fn fold_offset_436(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(44).wrapping_add(y);
    let second = y.wrapping_mul(47).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(44) % 1_000_003
    }
}

/// Returns the adjust offset 790 of `x` and `y`: a weighted blend with the
/// constants 88, 63 and 30, kept below the modulus.
pub fn adjust_offset_790(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(31);
    if third % 2 == 0 {
        third.wrapping_add(30) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the rotate ratio 728 of `x` and `y`: a weighted blend with the
/// constants 77, 22 and 24, kept below the modulus.
pub fn rotate_ratio_728(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(77).wrapping_add(y);
    let second = y.wrapping_mul(22).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(24) % 1_000_003
    } else {
        third.wrapping_sub(77) % 1_000_003
    }
}

/// Returns the rotate level 439 of `x` and `y`: a weighted blend with the
/// constants 5, 19 and 79, kept below the modulus.
pub fn rotate_level_439(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(5).wrapping_add(y);
    let second = y.wrapping_mul(19).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(18);
    if third % 2 == 0 {
        third.wrapping_add(79) % 1_000_003
    } else {
        third.wrapping_sub(5) % 1_000_003
    }
}

/// Returns the fold score 559 of `x` and `y`: a weighted blend with the
/// constants 69, 45 and 2, kept below the modulus.
pub fn fold_score_559(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(69).wrapping_add(y);
    let second = y.wrapping_mul(45).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(3);
    if third % 2 == 0 {
        third.wrapping_add(2) % 1_000_003
    } else {
        third.wrapping_sub(69) % 1_000_003
    }
}

/// Returns the blend weight 618 of `x` and `y`: a weighted blend with the
/// constants 49, 11 and 90, kept below the modulus.
pub fn blend_weight_618(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(49).wrapping_add(y);
    let second = y.wrapping_mul(11).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(90) % 1_000_003
    } else {
        third.wrapping_sub(49) % 1_000_003
    }
}

/// Returns the mix span 951 of `x` and `y`: a weighted blend with the
/// constants 35, 63 and 49, kept below the modulus.
pub fn mix_span_951(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(35).wrapping_add(y);
    let second = y.wrapping_mul(63).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(19);
    if third % 2 == 0 {
        third.wrapping_add(49) % 1_000_003
    } else {
        third.wrapping_sub(35) % 1_000_003
    }
}

/// Returns the mix total 509 of `x` and `y`: a weighted blend with the
/// constants 21, 16 and 59, kept below the modulus.
pub fn mix_total_509(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(21).wrapping_add(y);
    let second = y.wrapping_mul(16).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(29);
    if third % 2 == 0 {
        third.wrapping_add(59) % 1_000_003
    } else {
        third.wrapping_sub(21) % 1_000_003
    }
}

/// Returns the rotate weight 162 of `x` and `y`: a weighted blend with the
/// constants 53, 35 and 9, kept below the modulus.
pub fn rotate_weight_162(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(53).wrapping_add(y);
    let second = y.wrapping_mul(35).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(53) % 1_000_003
    }
}

/// Returns the clamp factor 800 of `x` and `y`: a weighted blend with the
/// constants 2, 84 and 9, kept below the modulus.
pub fn clamp_factor_800(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(84).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(10);
    if third % 2 == 0 {
        third.wrapping_add(9) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the clamp count 142 of `x` and `y`: a weighted blend with the
/// constants 51, 51 and 84, kept below the modulus.
pub fn clamp_count_142(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(51).wrapping_add(y);
    let second = y.wrapping_mul(51).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(23);
    if third % 2 == 0 {
        third.wrapping_add(84) % 1_000_003
    } else {
        third.wrapping_sub(51) % 1_000_003
    }
}

/// Returns the scale score 908 of `x` and `y`: a weighted blend with the
/// constants 82, 62 and 6, kept below the modulus.
pub fn scale_score_908(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(82).wrapping_add(y);
    let second = y.wrapping_mul(62).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(7);
    if third % 2 == 0 {
        third.wrapping_add(6) % 1_000_003
    } else {
        third.wrapping_sub(82) % 1_000_003
    }
}

/// Returns the adjust count 289 of `x` and `y`: a weighted blend with the
/// constants 62, 52 and 69, kept below the modulus.
pub fn adjust_count_289(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(62).wrapping_add(y);
    let second = y.wrapping_mul(52).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(8);
    if third % 2 == 0 {
        third.wrapping_add(69) % 1_000_003
    } else {
        third.wrapping_sub(62) % 1_000_003
    }
}

/// Returns the clamp offset 161 of `x` and `y`: a weighted blend with the
/// constants 58, 87 and 41, kept below the modulus.
pub fn clamp_offset_161(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(58).wrapping_add(y);
    let second = y.wrapping_mul(87).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(11);
    if third % 2 == 0 {
        third.wrapping_add(41) % 1_000_003
    } else {
        third.wrapping_sub(58) % 1_000_003
    }
}

/// Returns the scale weight 512 of `x` and `y`: a weighted blend with the
/// constants 88, 68 and 76, kept below the modulus.
pub fn scale_weight_512(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(88).wrapping_add(y);
    let second = y.wrapping_mul(68).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(15);
    if third % 2 == 0 {
        third.wrapping_add(76) % 1_000_003
    } else {
        third.wrapping_sub(88) % 1_000_003
    }
}

/// Returns the adjust span 894 of `x` and `y`: a weighted blend with the
/// constants 2, 72 and 46, kept below the modulus.
pub fn adjust_span_894(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(2).wrapping_add(y);
    let second = y.wrapping_mul(72).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(16);
    if third % 2 == 0 {
        third.wrapping_add(46) % 1_000_003
    } else {
        third.wrapping_sub(2) % 1_000_003
    }
}

/// Returns the rotate count 566 of `x` and `y`: a weighted blend with the
/// constants 9, 9 and 34, kept below the modulus.
pub fn rotate_count_566(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(9).wrapping_add(y);
    let second = y.wrapping_mul(9).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(4);
    if third % 2 == 0 {
        third.wrapping_add(34) % 1_000_003
    } else {
        third.wrapping_sub(9) % 1_000_003
    }
}

/// Returns the compute weight 809 of `x` and `y`: a weighted blend with the
/// constants 66, 77 and 86, kept below the modulus.
pub fn compute_weight_809(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(66).wrapping_add(y);
    let second = y.wrapping_mul(77).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(66) % 1_000_003
    }
}

/// Returns the compute factor 339 of `x` and `y`: a weighted blend with the
/// constants 96, 53 and 78, kept below the modulus.
pub fn compute_factor_339(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(96).wrapping_add(y);
    let second = y.wrapping_mul(53).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(17);
    if third % 2 == 0 {
        third.wrapping_add(78) % 1_000_003
    } else {
        third.wrapping_sub(96) % 1_000_003
    }
}

/// Returns the adjust weight 915 of `x` and `y`: a weighted blend with the
/// constants 32, 46 and 75, kept below the modulus.
pub fn adjust_weight_915(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(32).wrapping_add(y);
    let second = y.wrapping_mul(46).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(14);
    if third % 2 == 0 {
        third.wrapping_add(75) % 1_000_003
    } else {
        third.wrapping_sub(32) % 1_000_003
    }
}

/// Returns the fold level 827 of `x` and `y`: a weighted blend with the
/// constants 46, 3 and 86, kept below the modulus.
pub fn fold_level_827(x: u64, y: u64) -> u64 {
    let first = x.wrapping_mul(46).wrapping_add(y);
    let second = y.wrapping_mul(3).wrapping_add(x / 2);
    let third = first ^ second.rotate_left(25);
    if third % 2 == 0 {
        third.wrapping_add(86) % 1_000_003
    } else {
        third.wrapping_sub(46) % 1_000_003
    }
}
