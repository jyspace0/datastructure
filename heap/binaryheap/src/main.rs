use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let mut heap = BinaryHeap::new();
    heap.push(30);
    heap.push(10);
    heap.push(50);
    println!("{:?}", heap.peek());

    while let Some(v) = heap.pop() {
        print!("{} ", v);
    }
    println!();

    let mut heap = BinaryHeap::new();
    for v in [5, 1, 8, 3] {
        heap.push(v);
    }
    println!("{:?}", heap.peek());

    while let Some(v) = heap.pop() {
        print!("{} ", v);
    }
    println!();

    let mut heap = BinaryHeap::new();
    heap.push(Reverse(30));
    heap.push(Reverse(10));
    heap.push(Reverse(50));

    while let Some(Reverse(v)) = heap.pop() {
        print!("{} ", v);
    }
    println!();

    let mut heap = BinaryHeap::new();
    for v in [5, 1, 8, 3] {
        heap.push(Reverse(v));
    }
    println!("{:?}", heap.peek());

    while let Some(Reverse(v)) = heap.pop() {
        print!("{} ", v);
    }
    println!();

    let mut heap = BinaryHeap::new();
    for v in [3, 7, 1] {
        heap.push(v);
    }

    let result = heap.into_sorted_vec();
    println!("{:?}", result);

    // 1. BinaryHeap, Reverse 사용
    // 2. [40, 10, 30, 20] 중 가장 작은 값 2개를 순서대로 뽑는 코드
    let mut heap = BinaryHeap::new();
    for v in [40, 10, 30, 20] {
        heap.push(Reverse(v));
    }
    let mut i = 0;
    while i < 2 {
        if let Some(Reverse(v)) = heap.pop() {
            println!("{}", v);
        }
        i += 1;
    }

    // 1. BinaryHeap을 이용한 우선순위 큐 (Priority Queue)
    // 2. 우선 순위가 높을수록 숫자가 높음
    // 3. data를 (우선순위, 할일) 묶음으로 입력
    println!("우선순위 큐: 높을수록 높음");
    let mut pq = BinaryHeap::new();

    // (우선순위, 할일) 묶음
    pq.push((2, "빨래"));
    pq.push((5, "보고서 제출"));
    pq.push((1, "청소"));

    while let Some((priority, task)) = pq.pop() {
        println!("{} 순위: {}", priority, task);
    }

    // 1. BinaryHeap을 이용한 우선순위 큐 (Priority Queue)
    // 2. 우선 순위가 낮을수록 숫자가 높음
    // 3. data를 (우선순위, 할일) 묶음으로 입력
    println!("우선순위 큐: 낮을수록 높음");
    let mut pq = BinaryHeap::new();

    // (우선순위, 할일) 묶음
    pq.push(Reverse((2, "빨래")));
    pq.push(Reverse((5, "보고서 제출")));
    pq.push(Reverse((1, "청소")));

    while let Some(Reverse((priority, task))) = pq.pop() {
        println!("{} 순위: {}", priority, task);
    }

    println!("우선순위 큐: 낮을수록 높음, 숫자가 같을 경우 할일 가나다 순임");
    let mut pq = BinaryHeap::new();

    // (우선순위, 할일) 묶음
    pq.push(Reverse((1, "청소")));
    pq.push(Reverse((5, "보고서 제출")));
    pq.push(Reverse((1, "설거지")));

    while let Some(Reverse((priority, task))) = pq.pop() {
        println!("{} 순위: {}", priority, task);
    }

    println!("우선순위 큐: 높을수록 높음, 숫자가 같을 경우 할일 가나다 역순임");
    let mut pq = BinaryHeap::new();

    // (우선순위, 할일) 묶음
    pq.push((1, "청소"));
    pq.push((5, "보고서 제출"));
    pq.push((1, "설거지"));

    while let Some((priority, task)) = pq.pop() {
        println!("{} 순위: {}", priority, task);
    }
}
