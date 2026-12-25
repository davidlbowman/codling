# needs: torch
import torch
from torch import Tensor, nn


class Noise(nn.Module):
    def __init__(self, share: float) -> None:
        super().__init__()
        self.share = share
        self.scale = nn.Parameter(torch.ones(1))

    def forward(self, values: Tensor) -> Tensor:
        if not self.training:
            return values
        mask = torch.rand_like(values) > self.share  #~
        return values * mask * self.scale


def latent(count: int, size: int) -> Tensor:
    return torch.randn(count, size)  #~


def order(count: int) -> list[int]:
    return torch.randperm(count).tolist()  #~


def even(count: int) -> Tensor:
    return torch.linspace(0, 1, count)
