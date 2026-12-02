"""Stand-ins for the two readers, built here from configurations (nothing is downloaded; the real weights and
tokenizers are not in the image): two different byte-level BPE tokenizers trained on the fixture's own text, and two
tiny random models of the readers' architectures, loaded back through sentence-transformers' CrossEncoder exactly as
the real ones would be (a sequence-classification ModernBERT for the 150 M; a Qwen3 causal model, read by the library's
LogitScore at its 'yes' and 'no' tokens, for the 0.6 B)."""
import os

os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("TRANSFORMERS_OFFLINE", "1")

SPECIAL = {"150m": ["[PAD]", "[CLS]", "[SEP]", "[UNK]", "[MASK]"],
           "0.6b": ["<|endoftext|>", "<|im_start|>", "<|im_end|>"]}
VOCAB = {"150m": 700, "0.6b": 1100}      # two sizes, so the two tokenizers cut text differently


def toy_tokenizer(template: str, texts):
    from tokenizers import Tokenizer, decoders, models, pre_tokenizers, trainers
    from transformers import PreTrainedTokenizerFast

    t = Tokenizer(models.BPE())
    t.pre_tokenizer = pre_tokenizers.ByteLevel(add_prefix_space=False)
    t.decoder = decoders.ByteLevel()
    tr = trainers.BpeTrainer(vocab_size=VOCAB[template], special_tokens=SPECIAL[template], show_progress=False,
                             initial_alphabet=pre_tokenizers.ByteLevel.alphabet())
    t.train_from_iterator(list(texts), tr)
    if template == "150m":
        tok = PreTrainedTokenizerFast(tokenizer_object=t, pad_token="[PAD]", cls_token="[CLS]", sep_token="[SEP]",
                                      unk_token="[UNK]", mask_token="[MASK]", clean_up_tokenization_spaces=False)
    else:
        tok = PreTrainedTokenizerFast(tokenizer_object=t, pad_token="<|endoftext|>", eos_token="<|im_end|>",
                                      additional_special_tokens=["<|im_start|>", "<|im_end|>"],
                                      clean_up_tokenization_spaces=False)
        tok.add_tokens(["yes", "no"])    # the 0.6 B reads its score at these two tokens
    return tok


def tiny_reader(template: str, tok, directory, seed: int):
    """A random 2-layer reader of width 32, saved with its tokenizer and loaded as the library's CrossEncoder."""
    import torch
    from sentence_transformers import CrossEncoder
    from transformers import ModernBertConfig, ModernBertForSequenceClassification, Qwen3Config, Qwen3ForCausalLM

    torch.manual_seed(seed)
    v = len(tok)
    if template == "150m":
        cfg = ModernBertConfig(vocab_size=v, hidden_size=32, intermediate_size=64, num_hidden_layers=2,
                               num_attention_heads=2, max_position_embeddings=4096, num_labels=1,
                               pad_token_id=tok.pad_token_id, cls_token_id=tok.cls_token_id,
                               sep_token_id=tok.sep_token_id, bos_token_id=tok.cls_token_id,
                               eos_token_id=tok.sep_token_id)
        model = ModernBertForSequenceClassification(cfg)
    else:
        cfg = Qwen3Config(vocab_size=v, hidden_size=32, intermediate_size=64, num_hidden_layers=2,
                          num_attention_heads=2, num_key_value_heads=1, head_dim=16, max_position_embeddings=4096,
                          tie_word_embeddings=False, pad_token_id=tok.pad_token_id)
        model = Qwen3ForCausalLM(cfg)
    os.makedirs(directory, exist_ok=True)
    model.save_pretrained(directory)
    tok.save_pretrained(directory)
    return CrossEncoder(str(directory), local_files_only=True, device="cpu")
