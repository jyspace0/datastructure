//               50
//           30     40
//       10   20  35
fn main() {
    let heap = vec![50, 30, 40, 10, 20, 35];
    // 현재 인덱스 위치 i = 1
    let i = 1; // 값 30이 있는 위치
    let left = 2 * i + 1; // 왼쪽 자식 인덱스
    let right = 2 * i + 2; // 오른쪽 자식 인덱스
    let parent = (i - 1) / 2; // 부모 인덱스
    println!("현재: {}", heap[i]); // 40
    println!("왼쪽 자식: {}", heap[left]); // 10
    println!("오른쪽 자식: {}", heap[right]); // 20
    println!("부모: {}", heap[parent]); // 50

    // 현재 위치 1 -> 2
    let i = 2; // 값 40이 있는 위치
    let left = 2 * i + 1; // 왼쪽 자식 인덱스: 5
    let right = 2 * i + 2; // 오른쪽 자식 인덱스: 6
    let parent = (i - 1) / 2; // 부모 인덱스: 0
    println!("현재: {}", heap[i]); // 30
    println!("부모: {}", heap[parent]); // 50
    if left < heap.len() {
        println!("왼쪽 자식: {}", heap[left]); // 35
    }
    if right < heap.len() {
        println!("오른쪽 자식: {}", heap[right]); // 범위 밖
    }

    let mut heap = vec![50, 30, 40, 10, 20, 35];

    heap.push(45);
    let mut idx = heap.len() - 1; // 새 값의 위치

    // 루트(0)가 아니고, 부모보다 크면 계속 위로 올라가요
    while idx > 0 {
        let parent = (idx - 1) / 2; // 부모 인덱스

        if heap[idx] > heap[parent] {
            heap.swap(idx, parent); // 부모와 자리 바꿈
            idx = parent; // 새 값이 올라간 위치로 이동
        } else {
            break; // 더 올라갈 필요가 없음
        }
    }
    println!("{:?}", heap);
}
