// 배낭에 담을 수 있는 최대 가치를 구함
fn knapsack(weight: &[usize], values: &[u32], capacity: usize) -> u32 {
    // 물건 개수
    let n = weight.len();
    // table[i][w]: 앞의 i개 물건, 무게 한도 w 일때의 최대 가치 (all 0 start)
    let mut table = vec![vec![0u32; capacity + 1]; n + 1];

    // 물건을 1번재부터 n번째까지 고려함
    for i in 1..=n {
        // i번째 물건의 무게와 가치임 (배열은 0 ~ i~1)
        let wt = weight[i - 1]; // 1, 3, 4
        let val = values[i - 1];

        // 무게 한도를 0 ~ capacity까지 모두 시험
        for w in 0..=capacity {
            // 일단 안담기를 기본값으로
            table[i][w] = table[i - 1][w];
            // 물건이 들어갈 만큼 한도가 되면 "담기"도 비교
            if wt <= w {
                let take = table[i - 1][w - wt] + val;
                // 담는 쪽이 더 크면 갱신
                if take > table[i][w] {
                    table[i][w] = take;
                }
            }
        }
    }
    // 모든 물건을 고려하고, 한도가 Capacity일때의 값
    println!("{:?}", table);
    table[n][capacity]
}

// 두 문자열의 최장 공통 부분 수열 길이 구하기
// Longest Common Subsequence 최장 공통 부분 수열
fn lcs(a: &str, b: &str) -> usize {
    // 글자 단위로 다루기 위해 Vec<char>로 바꿈
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();

    // 두문자열의 길이
    let (n, m) = (a.len(), b.len());

    // (n+1) X (m+1) 표를 0으로 초기화
    let mut table = vec![vec![0usize; m + 1]; n + 1];

    // 첫 문자열 글자를 하나씩 고려
    for i in 1..=n {
        // 둘째 문자열 글자를 하나씩 고려
        for j in 1..=m {
            if a[i - 1] == b[j - 1] {
                // 글자가 같으면 대각선 위 칸에 1을 더함
                table[i][j] = table[i - 1][j - 1] + 1;
            } else {
                // 다르면 위칸과 왼쪽 칸 중 큰 값을 가져와요
                table[i][j] = table[i - 1][j].max(table[i][j - 1]);
            }
        }
    }
    // 두 문자열 전체를 본 칸이 답이에요
    table[n][m]
}

fn main() {
    // 무게 [1, 3, 4], 가치 [15, 20, 30], 한도 4 (답: 35, 1번 + 3번)
    println!("{}", knapsack(&[1, 3, 4], &[15, 20, 30], 4));

    // 무게 [2, 3, 4], 가치 [3, 4, 5], 한도 5 (답: 35, 1번 + 3번)
    println!("{}", knapsack(&[2, 3, 4], &[3, 4, 5], 5));

    // "ABCBD"와 "BDCB"의 LCS는 BCB로 길이 3
    println!("{}", lcs("ABCBD", "BDCB"));

    // "ABCD"와 "ACBD"의 LCS는 BCB로 길이 3
    println!("{}", lcs("ABCD", "ACBD"));
}
