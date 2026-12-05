// 피보나치를 구하는 함수 (호출 횟수를 세는 카운터 포함)
fn fib(n: u32, count: &mut u32) -> u64 {
    // 함수가 불릴때 마다 호출 횟수를 1 늘린다.
    *count += 1;

    // 멈추는 조건: fib(0)은 0, fib(1)은 1
    if n == 0 {
        return 0;
    }

    if n == 1 {
        return 1;
    }

    // 앞의 두 수를 각각 재귀로 구해서 더해요
    fib(n - 1, count) + fib(n - 2, count)
}

// 메모제이션을 쓴 피보나치 (호출 횟수 카운터 포함)
fn fib_memo(n: usize, memo: &mut Vec<Option<u64>>, count: &mut u32) -> u64 {
    // 함수가 불릴 때마다 호출 횟수 1 늘려요
    *count += 1;
    println!("호출된 값 = {}", n);

    // 메모에 이미 답이 적혀 있으면 바로 꺼내서 돌려줘요
    if let Some(value) = memo[n] {
        return value;
    }

    // 멈추는 조건: fib(0)은 0, fib(1)은 1
    let result = if n == 0 {
        0
    } else if n == 1 {
        1
    } else {
        // 앞의 두 수를 구해서 더해요 (메모를 계속 빌려서 넘겨요)
        fib_memo(n - 1, memo, count) + fib_memo(n - 2, memo, count)
    };

    // 계산된 답을 메모에 적어 둬요
    memo[n] = Some(result);
    result
}

// 동적 계획법으로 피보나치를 구하는 함수 (재귀 없음)
fn fib_dp(n: usize) -> u64 {
    // n이 0이면 표를 만들 필요 없이 바로 0임
    if n == 0 {
        return 0;
    }

    // 0번부터 n번까지 답을 적을 표를 0으로 채움
    let mut table = vec![0; n + 1];

    // 가장 작은 문제의 답부터 적어 둬요 (fib(0)은 이미 0)
    table[1] = 1;

    // 2번부터 n번까지 작은 것부터 차례로 채워요
    for i in 2..=n {
        // 바로 앞 두 칸의 답을 더하면 지금 칸의 답이에요
        table[i] = table[i - 1] + table[i - 2];
    }
    // 맨 끝 칸이 우리가 원하는 답임
    table[n]
}

// 계단오르기 (1번에 1 또는 2간) 경우의 수
// 예) 3칸 - 1+1+1, 1+2, 2+1 -> 3번
fn climb(n: usize) -> u64 {
    // n이 0이면 경우의 수가 0
    if n == 0 {
        return 0;
    } else if n == 1 {
        return 1;
    } else if n == 2 {
        return 2;
    }

    // 경우의 수를 table
    // 1칸 (1가지) - 1
    // 2칸 (2가지) - 1+1, 2
    // 3칸 (3가지) - 1+1+1, 1+2, 2+1
    // 4칸 (5가지) - 1+1+1+1, 2+1+1, 1+2+1, 1+1+2, 2+2
    // tabble[current] = table[current - 1] + table[current - 2];
    let mut table = vec![0; n + 1];
    table[1] = 1;
    table[2] = 2;
    for current in 3..=n {
        table[current] = table[current - 1] + table[current - 2];
    }
    table[n]
}

fn climb2(n: usize) -> u64 {
    // 0칸: 1개 - 0칸은 오를 방법이 없음으로 1개
    // 1칸: 1개 - 1
    // 2칸: 2개 - 1, 2
    // 3칸: 4개 - 1+1+1, 2+1, 1+2, 3
    // 4칸: 7개 - 1+1+1+1, 2+1+1, 1+2+1, 1+1+2, 2+2, 3+1, 1+3
    // 5칸: 13개 - 1+1+1+1+1, 2+1+1+1, 1+2+1+1, 1+1+2+1, 1+1+1+2, 2+2+1,
    //             2+1+2, 1+2+2, 1+1+3, 1+3+1, 3+1+1, 2+3, 3+2
    // table[current] = table[current-1]+table[current-2]+table[current-3];

    // 얼리 리턴
    if n == 0 || n == 1 {
        return 1;
    } else if n == 2 {
        return 2;
    }

    let mut table = vec![0; n + 1];
    table[0] = 1;
    table[1] = table[0];
    table[2] = table[0] + table[1];
    for curr in 3..=n {
        table[curr] = table[curr - 1] + table[curr - 2] + table[curr - 3];
    }
    table[n]
}
fn main() {
    // 호출 횟수를 담을 변수를 0으로 시작
    let mut count = 0;

    // fib(30)을 구해요. (&mut count로 카운터를 빌려줘요)
    let result = fib(30, &mut count);
    println!("fib(30)= {}, 호출횟수 = {}", result, count);

    let mut count = 0;
    let result = fib(5, &mut count);
    println!("fib(5)= {}, 호출횟수 = {}", result, count);

    let n = 30;
    let mut memo = vec![None; n + 1];
    let mut count = 0;
    let result = fib_memo(n, &mut memo, &mut count);
    println!("fib_memo(30)= {}, 호출횟수= {}", result, count);

    let n = 5;
    let mut memo = vec![None; n + 1];
    let mut count = 0;
    let result = fib_memo(n, &mut memo, &mut count);
    println!("fib_memo(5)= {}, 호출횟수= {}", result, count);

    // fib(30)을 구해서 출력 (832040)
    println!("fib_dp(30)= {}", fib_dp(30));

    // climb(n)을 구해서 출력
    println!("climb(0)= {}", climb(0));
    println!("climb(1)= {}", climb(1));
    println!("climb(2)= {}", climb(2));
    println!("climb(3)= {}", climb(3));
    println!("climb(4)= {}", climb(4));
    println!("climb(5)= {}", climb(5));

    // climb2(n)을 구해서 출력
    println!("climb(0)= {}", climb2(0));
    println!("climb(1)= {}", climb2(1));
    println!("climb(2)= {}", climb2(2));
    println!("climb(3)= {}", climb2(3));
    println!("climb(4)= {}", climb2(4));
    println!("climb(5)= {}", climb2(5));

    // u64::MAX
    println!("{}", u64::MAX);
}
