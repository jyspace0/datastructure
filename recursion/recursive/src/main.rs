// 1 ~ n 까지의 합을 재귀로 구하는 함수
fn sum_to(n: u32) -> u32 {
    // 멈추는 조건: 0이면 더 이상 더할 것이 없음
    if n == 0 {
        return 0;
    }

    // n에 다가 n-1까지의 합을 더함.
    n + sum_to(n - 1)
}

// 1 ~ n까지 곱한 결과를 재귀로 구하는 함수
fn factorial(n: u64) -> u64 {
    // 멈추는 조건: n이 1이면 더 이상 곱할 것이 없음
    if n == 0 || n == 1 {
        return 1;
    }

    n * factorial(n - 1)
}

fn main() {
    println!("{}", sum_to(3));
    println!("{}", factorial(0));
    println!("{}", factorial(1));
    println!("{}", factorial(2));
    println!("{}", factorial(3));
    println!("{}", factorial(4));
    println!("{}", factorial(5));
}
