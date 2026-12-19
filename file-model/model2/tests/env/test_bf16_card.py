"""A bf16 matrix product runs on the card (run with --gpus all, card gate free)."""
import torch


def test_bf16_matmul_on_card():
    assert torch.cuda.is_available()
    a = torch.tensor([[1.0, 2.0], [3.0, 4.0]], dtype=torch.bfloat16, device="cuda")
    b = torch.tensor([[5.0, 6.0], [7.0, 8.0]], dtype=torch.bfloat16, device="cuda")
    c = a @ b
    assert c.dtype == torch.bfloat16 and c.device.type == "cuda"
    # worked by hand: [[1*5+2*7, 1*6+2*8],[3*5+4*7, 3*6+4*8]] = [[19,22],[43,50]], all exact in bf16
    assert c.float().cpu().tolist() == [[19.0, 22.0], [43.0, 50.0]]
