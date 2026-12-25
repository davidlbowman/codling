import queue
import threading


class Thumbnailer:
    def __init__(self) -> None:
        self.jobs: queue.Queue[str | None] = queue.Queue()
        self.done: list[str] = []
        self.worker = threading.Thread(target=self.run, daemon=True)  #?

    def begin(self) -> None:
        self.worker.start()  #~

    def run(self) -> None:
        while (name := self.jobs.get()) is not None:
            self.done.append(name.replace(".jpg", "_small.jpg"))

    def add(self, name: str) -> None:
        self.jobs.put(name)

    def close(self) -> None:
        self.jobs.put(None)
        self.worker.join()
