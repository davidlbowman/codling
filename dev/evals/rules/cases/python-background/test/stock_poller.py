# needs: apscheduler
from threading import Timer

from apscheduler.schedulers.background import BackgroundScheduler


class StockPoller:
    def __init__(self) -> None:
        self.levels: dict[str, int] = {}
        self.scheduler = BackgroundScheduler()  #?

    def poll(self) -> None:
        for sku in self.levels:
            self.levels[sku] = max(self.levels[sku] - 1, 0)

    def open_shop(self) -> None:
        self.scheduler.add_job(self.poll, "interval", minutes=5)  #?
        self.scheduler.start()  #~

    def restock(self, sku: str, after: float) -> None:
        def arrive() -> None:
            self.levels[sku] = self.levels.get(sku, 0) + 10

        timer = Timer(after, arrive)  #?
        timer.start()  #~
