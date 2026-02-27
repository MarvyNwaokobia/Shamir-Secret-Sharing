use num_bigint::{BigUint, RandBigInt};
use num_traits::{One, Zero};
use rand::thread_rng;

fn prime() -> BigUint {
    (BigUint::one() << 127u32) - BigUint::one()
}

struct Polynomial {
    coefficients: Vec<BigUint>,
    prime: BigUint,
}

impl Polynomial {
    fn new(secret: BigUint, threshold: usize, prime: BigUint) -> Self {
        assert!(threshold >= 1, "threshold must be at least 1");
        let mut rng = thread_rng();
        let mut coefficients = vec![secret];
        for _ in 1..threshold {
            coefficients.push(rng.gen_biguint_range(&BigUint::zero(), &prime));
        }
        Polynomial { coefficients, prime }
    }

    fn evaluate(&self, x: &BigUint) -> BigUint {
        let mut result = BigUint::zero();
        for coeff in self.coefficients.iter().rev() {
            result = (result * x + coeff) % &self.prime;
        }
        result
    }
}

pub struct Share {
    pub x: BigUint,
    pub y: BigUint,
}

pub fn split(secret: BigUint, n: usize, threshold: usize) -> Vec<Share> {
    assert!(threshold <= n, "threshold must not exceed n");
    let p = prime();
    assert!(secret < p, "secret must be smaller than the field prime");

    let poly = Polynomial::new(secret, threshold, p.clone());

    (1..=n)
        .map(|i| {
            let x = BigUint::from(i as u64);
            let y = poly.evaluate(&x);
            Share { x, y }
        })
        .collect()
}

fn mod_inverse(a: &BigUint, p: &BigUint) -> BigUint {
    a.modpow(&(p - BigUint::from(2u64)), p)
}

fn sub_mod(a: &BigUint, b: &BigUint, p: &BigUint) -> BigUint {
    if a >= b {
        (a - b) % p
    } else {
        p - (b - a) % p
    }
}

pub fn combine(shares: &[Share]) -> BigUint {
    let p = prime();
    let mut secret = BigUint::zero();

    for (i, share_i) in shares.iter().enumerate() {
        let mut numerator = BigUint::one();
        let mut denominator = BigUint::one();

        for (j, share_j) in shares.iter().enumerate() {
            if i == j {
                continue;
            }
            numerator = numerator * (p.clone() - &share_j.x) % &p;
            let diff = sub_mod(&share_i.x, &share_j.x, &p);
            denominator = denominator * diff % &p;
        }

        let lagrange = numerator * mod_inverse(&denominator, &p) % &p;
        secret = (secret + &share_i.y * lagrange) % &p;
    }

    secret
}

fn main() {
    let secret_value: u64 = 1234567890;
    let n = 5;
    let threshold = 3;

    let secret = BigUint::from(secret_value);
    println!("=== Shamir's Secret Sharing ===");
    println!("Secret  : {}", secret);
    println!("Shares  : {n}");
    println!("Threshold: {threshold}");
    println!();

    let shares = split(secret.clone(), n, threshold);
    println!("Generated shares:");
    for s in &shares {
        println!("  ({}, {})", s.x, s.y);
    }
    println!();

    let subset = &shares[..threshold];
    let recovered = combine(subset);
    println!("Reconstructed from shares {:?}:", (1..=threshold).collect::<Vec<_>>());
    println!("  Recovered secret: {}", recovered);
    println!("  Match: {}", recovered == secret);
    println!();

    let other_subset = vec![shares[0].clone(), shares[2].clone(), shares[4].clone()];
    let recovered2 = combine(&other_subset);
    println!("Reconstructed from shares [1, 3, 5]:");
    println!("  Recovered secret: {}", recovered2);
    println!("  Match: {}", recovered2 == secret);
    println!();

    let insufficient = &shares[..threshold - 1];
    let wrong = combine(insufficient);
    println!("Attempted reconstruction from only {} share(s) (insufficient):", threshold - 1);
    println!("  Result : {}", wrong);
    println!("  Match  : {} (expected false)", wrong == secret);
}
