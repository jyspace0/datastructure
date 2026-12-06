// 금액 amount를 만드는 최소 동전 개수를 구해요 (못 만들면 None)
fn coin_change(coins: &[u32], amount: usize) -> Option<u32> {
    // table[i]: i원을 만드는 최소 동전 개수 (None이면 아직 못 만듬)
    let mut table: Vec<Option<u32>> = vec![None; amount + 1];

    // 0원이면 동전 0개로 만들 수 있다.
    table[0] = Some(0);

    // 1원부터 amount원까지 작은 금액부터 채워요
    for i in 1..=amount {
        // 모든 동전을 마지막 동전 후보로 시험
        for &c in coins {
            let c = c as usize; // 인덱스 계산을 이해 usize로 변환

            // 동전이 금액보다 크면 쓸 수 없음
            if c > i {
                continue;
            }

            // i - c 원을 만들 수 있으면, 동전 하나를 더해 후보를 받음
            if let Some(prev) = table[i - c] {
                let candidate = prev + 1;
                // 지금 칸이 비었거나 후보가 더 적으면 갱신해요
                match table[i] {
                    None => table[i] = Some(candidate),
                    Some(best) if candidate < best => table[i] = Some(candidate),
                    _ => {}
                }
            }
        }
    }

    // table
    println!("{:?}", table);
    // 목표 금액 칸이 답이에요
    table[amount]
}

// 순서를 구별하지 않고 금액을 만드는 방법의 수 (조합 방법)
fn count_way(coins: &[u32], amount: usize) -> u64 {
    // table[i]: i원을 만드는 방법의 수 (0원은 아무것도 안 쓰는 1가지)
    let mut table = vec![0u64; amount + 1];
    table[0] = 1;

    // 동전은 바깥 반복문 (한 종류씩 차례로 허용)
    for &c in coins {
        let c = c as usize;
        // 그 동전으로 만들 수 있는 금액 목표
        for i in c..=amount {
            // i-c원을 만드는 방법 뒤에 동전 c를 붙이는 방법 더해요
            table[i] += table[i - c];
        }
    }

    println!("{:?}", table);
    // 목표 금액 칸이 만드는 방법 횟수
    table[amount]
}

// 순서를 구별해서 금액을 만드는 방법의 수 (순열 방법)
fn count_way2(coins: &[u32], amount: usize) -> u64 {
    // table[i]: i원을 만드는 방법의 수 (0원은 아무것도 안 쓰는 1가지)
    let mut table = vec![0u64; amount + 1];
    table[0] = 1;

    // 금액 바깥, 동전 안쪽
    for i in 1..=amount {
        // 그 동전으로 만들 수 있는 금액 목표
        for &c in coins {
            let c = c as usize;
            // 동전이 금액보다 크면 쓸 수 없음
            if c > i {
                continue;
            }
            // i-c원을 만드는 방법 뒤에 동전 c를 붙이는 방법 더해요
            table[i] += table[i - c];
        }
    }

    // 목표 금액 칸이 만드는 방법 횟수
    table[amount]
}

fn main() {
    // 동전 1, 3, 4원으로 6원을 만들기 (Some(2), 3 + 3)
    println!("첫번째");
    println!("{:?}", coin_change(&[1, 3, 4], 6));

    // 동전 2원으로 3원은 만들 수 없음 (None)
    println!("두번째");
    println!("{:?}", coin_change(&[2], 3));

    // 동전 [2,5]원으로 7원은 만들기
    println!("세번째");
    println!("{:?}", coin_change(&[2, 5], 7));

    // 동전 2, 5원으로 7원 만드는 방법
    println!("네번째");
    println!("{}", count_way(&[2, 5], 7));

    // 동전 2, 5원으로 7원 만드는 방법(순서)
    println!("5번째");
    println!("{}", count_way2(&[2, 5], 7));

    // 동전 1, 2원으로 4원 만드는 방법(순서x 조합, 순서o 순열)
    println!("6번째");
    println!(
        "순서X : {}, 순서O : {}",
        count_way(&[1, 2], 4),
        count_way2(&[1, 2], 4)
    );

    // 동전 1, 2원으로 4원 만드는 방법(순서x 조합, 순서o 순열)
    println!("7번째");
    println!(
        "순서X : {}, 순서O : {}",
        count_way(&[1, 3, 4], 6),
        count_way2(&[1, 3, 4], 6)
    );
}
