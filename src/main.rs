use blake2::{Blake2b512, Blake2s256};
use rand::Rng;
use sha2::{Digest, Sha256};
use sha3::{Keccak256, Sha3_256};
use std::time::Instant;

// Конфигурация теста
const SIZES: &[usize] = &[1024, 10240, 102400, 1048576]; // 1KB, 10KB, 100KB, 1MB
const ITERATIONS: usize = 10; // Количество измерений для каждого размера

// Генерация тестовых данных
fn generate_test_data(size: usize) -> Vec<u8> {
    let mut rng = rand::thread_rng();
    (0..size).map(|_| rng.gen()).collect()
}

// Бенчмарк для SHA-256
fn benchmark_sha256(data: &[u8], iterations: usize) -> f64 {
    let mut times = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let start = Instant::now();
        let _hash = Sha256::digest(data);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    times.iter().sum::<f64>() / iterations as f64
}

// Бенчмарк для SHA-3
fn benchmark_sha3(data: &[u8], iterations: usize) -> f64 {
    let mut times = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let start = Instant::now();
        let _hash = Sha3_256::digest(data);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    times.iter().sum::<f64>() / iterations as f64
}

// Бенчмарк для Keccak (Ethereum)
fn benchmark_keccak(data: &[u8], iterations: usize) -> f64 {
    let mut times = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let start = Instant::now();
        let _hash = Keccak256::digest(data);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    times.iter().sum::<f64>() / iterations as f64
}

// Бенчмарк для BLAKE2s (256-битная версия)
fn benchmark_blake2s(data: &[u8], iterations: usize) -> f64 {
    let mut times = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let start = Instant::now();
        let _hash = Blake2s256::digest(data);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    times.iter().sum::<f64>() / iterations as f64
}

// Бенчмарк для BLAKE2b (512-битная версия, для сравнения)
fn benchmark_blake2b(data: &[u8], iterations: usize) -> f64 {
    let mut times = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let start = Instant::now();
        let _hash = Blake2b512::digest(data);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    times.iter().sum::<f64>() / iterations as f64
}

// Бенчмарк для BLAKE3
fn benchmark_blake3(data: &[u8], iterations: usize) -> f64 {
    let mut times = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let start = Instant::now();
        let _hash = blake3::hash(data);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    times.iter().sum::<f64>() / iterations as f64
}

fn print_table_header() {
    println!();
    println!("═══════════════════════════════════════════════════════════════════════════════════════════════════════");
    println!(
        "                     Таблица 1 - Сравнительный анализ производительности хеш-функций"
    );
    println!("                             (время вычислений, миллисекунды)");
    println!("═══════════════════════════════════════════════════════════════════════════════════════════════════════");
    println!();
    println!("+------------+----------+----------+----------+----------+----------+----------+");
    println!("| Размер     | SHA-256  | SHA-3    | Keccak   | BLAKE2s  | BLAKE2b  | BLAKE3   |");
    println!("| данных     | (мс)     | (мс)     | (мс)     | (мс)     | (мс)     | (мс)     |");
    println!("+------------+----------+----------+----------+----------+----------+----------+");
}

fn print_table_row(
    size: usize,
    sha256: f64,
    sha3: f64,
    keccak: f64,
    blake2s: f64,
    blake2b: f64,
    blake3: f64,
) {
    let size_str = match size {
        1024 => "1 KB",
        10240 => "10 KB",
        102400 => "100 KB",
        1048576 => "1 MB",
        _ => "?",
    };
    println!(
        "| {:<9} | {:<8.4} | {:<8.4} | {:<8.4} | {:<8.4} | {:<8.4} | {:<8.4} |",
        size_str, sha256, sha3, keccak, blake2s, blake2b, blake3
    );
    println!("+------------+----------+----------+----------+----------+----------+----------+");
}

fn main() {
    print_table_header();

    for &size in SIZES {
        let size_name = match size {
            1024 => "1 KB",
            10240 => "10 KB",
            102400 => "100 KB",
            1048576 => "1 MB",
            _ => "?",
        };
        println!("Генерация данных размером {}...", size_name);
        let data = generate_test_data(size);

        println!(
            "Выполняется {} итераций для каждого алгоритма...",
            ITERATIONS
        );

        let t_sha256 = benchmark_sha256(&data, ITERATIONS);
        let t_sha3 = benchmark_sha3(&data, ITERATIONS);
        let t_keccak = benchmark_keccak(&data, ITERATIONS);
        let t_blake2s = benchmark_blake2s(&data, ITERATIONS);
        let t_blake2b = benchmark_blake2b(&data, ITERATIONS);
        let t_blake3 = benchmark_blake3(&data, ITERATIONS);

        print_table_row(
            size, t_sha256, t_sha3, t_keccak, t_blake2s, t_blake2b, t_blake3,
        );
    }
}
