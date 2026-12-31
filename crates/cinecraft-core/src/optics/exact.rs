//! Конечное |x| = m · 2^e. Нормализация субнормальных не нужна.
fn parts(x: f64) -> (u64, i32) {
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 2047) as i32;
    let fraction = bits & ((1 << 52) - 1);
    (fraction | (u64::from(exp != 0) << 52), exp.max(1) - 1075)
}

pub(super) fn width_limits(w: f64, b: u32, h: f64, a: u32) -> bool {
    // Стороны 1..1000: общий показатель −52, сдвиг не более 9.
    let product = |l, k: u32| {
        let (m, e) = parts(l);
        (u128::from(m) * u128::from(k)) << (e + 52)
    };
    product(w, b) <= product(h, a)
}

// Младший бит 2^-2150 оставляет два запасных бита даже при d=2^-1074.
// Верх суммы ниже 2^2049. Слова от младшего к старшему.
const BASE: i32 = -2150;
type Words = [u64; 66];
fn product(a: f64, b: f64) -> Words {
    let (x, i) = parts(a);
    let (y, j) = parts(b);
    let p = u128::from(x) * u128::from(y);
    let offset = (i + j - BASE) as usize;
    let mut words = [0; 66];
    for (k, v) in [p as u64, (p >> 64) as u64].into_iter().enumerate() {
        let index = offset / 64 + k;
        let shift = offset % 64;
        words[index] |= v << shift;
        if shift != 0 {
            words[index + 1] |= v >> (64 - shift);
        }
    }
    words
}

/// RN((c*d + f*x)/d), c,f,d положительны. Знак определяем до деления.
pub(super) fn coordinate(c: f64, f: f64, x: f64, d: f64) -> f64 {
    if x == 0. {
        return c;
    }
    let mut sum = product(c, d);
    let mut term = product(f, x);
    let negative = x < 0. && sum.iter().rev().lt(term.iter().rev());
    if negative {
        std::mem::swap(&mut sum, &mut term);
    }
    let mut carry = false;
    for (word, rhs) in sum.iter_mut().zip(term) {
        (*word, carry) = if x < 0. {
            word.borrowing_sub(rhs, carry)
        } else {
            word.carrying_add(rhs, carry)
        };
    }
    debug_assert!(!carry);
    let (m, e) = parts(d);
    let divisor = u128::from(m);
    let mut remainder = 0;
    for word in sum.iter_mut().rev() {
        let n = (remainder << 64) | u128::from(*word);
        *word = (n / divisor) as u64;
        remainder = n % divisor;
    }
    let value = round(&sum, BASE - e, remainder != 0);
    if negative { -value } else { value }
}

fn round(words: &Words, base: i32, inexact: bool) -> f64 {
    let Some(top) = words.iter().rposition(|&w| w != 0) else {
        return 0.;
    };
    let exponent = base + 64 * top as i32 + 63 - words[top].leading_zeros() as i32;
    if exponent > 1023 {
        return f64::INFINITY;
    }
    let unit = exponent.max(-1022) - 52;
    let shift = (unit - base) as usize;
    let bit = |i: usize| (words[i / 64] >> (i % 64)) & 1;
    let mantissa = (shift..shift + 53).rev().fold(0, |m, i| (m << 1) | bit(i));
    let guard = shift - 1;
    let sticky = inexact
        || words[..guard / 64].iter().any(|&w| w != 0)
        || words[guard / 64] & ((1u64 << (guard % 64)) - 1) != 0;
    let up = bit(guard) != 0 && (sticky || mantissa & 1 != 0);
    // Скрытая единица и перенос округления входят в поле порядка сложением.
    f64::from_bits((((unit + 1074) as u64) << 52) + mantissa + u64::from(up))
}
