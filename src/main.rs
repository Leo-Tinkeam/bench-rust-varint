use std::time::Instant;
use std::io::Cursor;

use bytes_varint::VarIntSupportMut;
use integer_encoding::VarIntWriter;
use rand::{rngs::StdRng, SeedableRng};
use rand_distr::{Distribution, Normal};
use varint_rs::VarintWriter;

fn generate(seed: u64, len: usize) -> Vec<i32> {
    let mut rng = StdRng::seed_from_u64(seed);

    // E[X] = 100
    // P(X < 0) = 25 %
    let distribution = Normal::new(100.0, 150.0).unwrap();

    let mut all_value = Vec::with_capacity(len);
    for _ in 1..len {
        let value = f32::round(distribution.sample(&mut rng)) as i32;
        all_value.push(value);
    }

    all_value
}

fn encode_varint_rs(values: &[i32]) -> Vec<u8> {
    let mut output = Vec::new();

    for &value in values {
        output.write_i32_varint(value).unwrap();
    }

    output
}

fn encode_varint_rs_all(values: &[i32]) -> Vec<u8> {
    let mut output = Vec::new();

    for &value in values {
        let mut buf = [0 as u8; 5];
        let mut writer = Cursor::new(&mut buf[..]);
        writer.write_i32_varint(value).unwrap();
        let len = writer.position() as usize;
        output.extend(buf[..len].into_iter());
    }

    output
}

fn encode_bytes_varint(values: &[i32]) -> Vec<u8> {
    let mut output = Vec::new();

    for &value in values {
        output.put_i32_varint(value);
    }

    output
}

fn encode_integer_encoding(values: &[i32]) -> Vec<u8> {
    let mut output: Vec<u8> = Vec::new();

    for &value in values {
        output.write_varint(value).unwrap();
    }

    output
}

fn main() {
    let vec_i32 = generate(42, 100_000_000);

    let start = Instant::now();
    let encoded_bytes_varint = encode_bytes_varint(&vec_i32);
    println!("Time for bytes-varint : {:?}", start.elapsed());

    let start = Instant::now();
    let encoded_integer_encoding = encode_integer_encoding(&vec_i32);
    println!("Time for integer-encoding : {:?}", start.elapsed());

    let start = Instant::now();
    let encoded_varint_rs = encode_varint_rs(&vec_i32);
    println!("Time for varint-rs : {:?}", start.elapsed());

    let start = Instant::now();
    let encoded_varint_rs_all = encode_varint_rs_all(&vec_i32);
    println!("Time for varint-rs all : {:?}", start.elapsed());

    assert_eq!(encoded_varint_rs.len(), encoded_bytes_varint.len());
    assert_eq!(encoded_varint_rs.len(), encoded_integer_encoding.len());
    assert_eq!(encoded_varint_rs.len(), encoded_varint_rs_all.len());
    for i in 0..encoded_varint_rs.len() {
        assert_eq!(encoded_varint_rs[i], encoded_bytes_varint[i]);
        assert_eq!(encoded_varint_rs[i], encoded_integer_encoding[i]);
        assert_eq!(encoded_varint_rs[i], encoded_varint_rs_all[i]);
    }
}