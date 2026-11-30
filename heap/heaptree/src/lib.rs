/// 최대 힙(Max-Heap)을 담는 구조체
pub struct MaxHeap {
    data: Vec<i32>, // 값들을 담는 Vec
}

impl MaxHeap {
    // 빈 힙 생성
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    // 값을 넣고 위로 올림
    pub fn push_shift_up(&mut self, value: i32) {
        self.data.push(value); // 맨끝에 값을 넣음
        let mut idx = self.data.len() - 1; // 맨끝에 넣은 값의 위치

        while idx > 0 {
            let parent = (idx - 1) / 2; // 맨끝에 넣은 값의 부모 위치

            if self.data[idx] > self.data[parent] {
                self.data.swap(idx, parent); // 부모와 위치 교체
                idx = parent; // 올라간 위치
            } else {
                break; // 올릴 필요가 없음
            }
        }
    }

    // 최대값을 꺼내고, 젤 끝 값으로 Shift_down
    pub fn pop_shift_down(&mut self) -> Option<i32> {
        // 빈 heap이면 None 리턴
        if self.data.is_empty() {
            return None;
        }

        let max = self.data[0]; // 꺼낼 값 별도 보관
        // 맨 끝값을 꺼낸다.
        let last = self.data.pop().unwrap(); // 빈 힙이 아니어서 unwrap 가능

        // 힙에 data 1개가 들어 있을 경우 max == last로 힙 data가 0개가 된다
        if !self.data.is_empty() {
            self.data[0] = last; // 맨 끝 값을 root에 넣는다.

            let mut idx = 0; // 값이 들어갈 위치 인덱스
            loop {
                let left = 2 * idx + 1;
                let right = 2 * idx + 2;
                let mut biggest = idx; // 자식들 중 큰 값의 위치

                // 왼쪽 자식이 범위 안에 있고, 나 보다 크면 위치 값 변경
                if left < self.data.len() && self.data[biggest] < self.data[left] {
                    biggest = left;
                }

                // 오른쪽 자식이 범위 안에 있고, 나 보다 크면 위치 값 변경
                if right < self.data.len() && self.data[biggest] < self.data[right] {
                    biggest = right;
                }

                // 나 보다 큰 자식이 없으면 멈춤
                if biggest == idx {
                    break;
                }

                // 나 보다 큰 값이 있던 위치로 값 교체, 위치 변경
                self.data.swap(idx, biggest);
                idx = biggest;
            }
        }

        // 꺼낸 max 값을 감싸서 돌려준다
        Some(max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_new() {
        let heap = MaxHeap::new();
        println!("{:?}", heap.data.get(0));
        assert_eq!(None, heap.data.get(0));
    }

    #[test]
    fn check_push_shift_up() {
        let mut heap = MaxHeap::new();
        for v in [50, 30, 40, 10, 20, 35, 45, 60] {
            heap.push_shift_up(v);
        }

        println!("{:?}", heap.data);
        assert_eq!(Some(60), heap.data.get(0).copied());

        let mut heap = MaxHeap::new();
        for v in [10, 20, 30, 40] {
            heap.push_shift_up(v);
        }
        println!("{:?}", heap.data);
        assert_eq!(Some(40), heap.data.get(0).copied());
    }

    #[test]
    fn check_pop_shift_down() {
        let mut heap = MaxHeap::new();
        for v in [60, 50, 45, 30, 20, 35, 40, 10] {
            heap.push_shift_up(v);
        }

        let max = heap.pop_shift_down();
        println!("꺼낸 값: {:?}, 꺼낸 후 배열: {:?}", max, heap.data);
        assert_eq!(Some(60), max);
        assert_eq!(50, heap.data[0]);

        let max = heap.pop_shift_down();
        println!("꺼낸 값: {:?}, 꺼낸 후 배열: {:?}", max, heap.data);
        assert_eq!(Some(50), max);
        assert_eq!(45, heap.data[0]);

        let mut heap = MaxHeap::new();
        heap.push_shift_up(10);
        let mut max = heap.pop_shift_down();
        println!("{:?}", max); // Some(10)
        assert_eq!(Some(10), max);
        max = heap.pop_shift_down();
        println!("{:?}", max); // None
        assert_eq!(None, max);

        match max {
            Some(v) => println!("{}", v),
            None => println!("비어 있음"),
        }
    }

    #[test]
    fn check_pop() {
        let mut heap = MaxHeap::new();
        for v in [3, 1, 2] {
            heap.push_shift_up(v); // 순서 없이 넣어요
        }

        // 비어 있을 때까지 꺼내요
        while let Some(v) = heap.pop_shift_down() {
            print!("{} ", v);
        }
        println!();
    }
}
