# needs: trio
import trio


class Elevator:
    def __init__(self, floors: int) -> None:
        self.floors = floors
        self.floor = 0

    async def move(self, target: int) -> None:
        while self.floor != target:
            await trio.sleep(1.5)  #~
            self.floor += 1 if target > self.floor else -1

    async def hold(self, seconds: float) -> None:
        deadline = trio.current_time() + seconds  #~
        await trio.sleep_until(deadline)  #~

    async def call(self, target: int) -> bool:
        if not 0 <= target < self.floors:
            return False
        with trio.move_on_after(60) as scope:  #?
            await self.move(target)
        return not scope.cancelled_caught
