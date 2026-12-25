import threading
from concurrent.futures import ThreadPoolExecutor


class Counter:
    def __init__(self) -> None:
        self.value = 0
        self.lock = threading.Lock()

    def add(self) -> None:
        with self.lock:
            self.value += 1


def test_threads_do_not_lose_counts() -> None:
    counter = Counter()
    threads = [threading.Thread(target=counter.add) for _ in range(20)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    assert counter.value == 20


def test_pool() -> None:
    counter = Counter()
    with ThreadPoolExecutor() as pool:
        for _ in range(100):
            pool.submit(counter.add)
    assert counter.value == 100
