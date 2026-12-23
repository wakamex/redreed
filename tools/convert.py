# /// script
# requires-python = ">=3.12"
# dependencies = ["gguf", "huggingface-hub", "numpy", "safetensors"]
# ///
"""Writes the 48 MB file that `redreed --model` loads: uv run tools/convert.py redreed-distilroberta-Q4_0.gguf

The tables of weights are rounded to 4 bits in ggml's Q4_0 format, the rest is kept as 32-bit numbers, and the file is in
ggml's GGUF format with the tensor names llama.cpp gives a BERT model. The model is distilroberta-base, trained further
to tell "read" said "red" from "reed", Apache-2.0.
"""
import json
import sys
from pathlib import Path

import gguf
import numpy as np
from huggingface_hub import snapshot_download
from safetensors.numpy import load_file

MODEL, REVISION = "wakamex/redreed-distilroberta-gguf", "517725c03b4315a81c58a22e64ad7f5473d33f76"
OUTER = {
    "roberta.embeddings.word_embeddings": "token_embd",
    "roberta.embeddings.position_embeddings": "position_embd",
    "roberta.embeddings.LayerNorm": "token_embd_norm",
    "lm_head.dense": "cls",
    "lm_head.layer_norm": "cls.norm",
}
LAYER = {
    "attention.self.query": "attn_q",
    "attention.self.key": "attn_k",
    "attention.self.value": "attn_v",
    "attention.output.dense": "attn_output",
    "attention.output.LayerNorm": "attn_output_norm",
    "intermediate.dense": "ffn_up",
    "output.dense": "ffn_down",
    "output.LayerNorm": "layer_output_norm",
}


def main(out: str):
    files = ["config.json", "model.safetensors", "vocab.json", "merges.txt"]
    source = Path(snapshot_download(MODEL, revision=REVISION, allow_patterns=files))
    config = json.loads((source / "config.json").read_text())
    weights = load_file(source / "model.safetensors")
    assert not weights["roberta.embeddings.token_type_embeddings.weight"].any(), "redreed leaves out the table of segments"

    names = {f"{ours}.{part}": f"{theirs}.{part}" for theirs, ours in OUTER.items() for part in ("weight", "bias")}
    for n in range(config["num_hidden_layers"]):
        for theirs, ours in LAYER.items():
            names |= {f"blk.{n}.{ours}.{part}": f"roberta.encoder.layer.{n}.{theirs}.{part}" for part in ("weight", "bias")}
    names["cls.output.bias"] = "lm_head.bias"

    file = gguf.GGUFWriter(out, "bert")
    file.add_name("DistilRoBERTa base, trained further for redreed")
    file.add_license("apache-2.0")
    file.add_source_url(f"https://huggingface.co/{MODEL}")
    file.add_file_type(gguf.LlamaFileType.MOSTLY_Q4_0)
    file.add_block_count(config["num_hidden_layers"])
    file.add_head_count(config["num_attention_heads"])
    file.add_embedding_length(config["hidden_size"])
    file.add_feed_forward_length(config["intermediate_size"])
    vocabulary = json.loads((source / "vocab.json").read_text())
    file.add_tokenizer_model("gpt2")
    file.add_token_list(sorted(vocabulary, key=vocabulary.get))
    file.add_token_merges((source / "merges.txt").read_text().rstrip("\n").split("\n")[1:])
    for ours, theirs in names.items():
        if theirs not in weights:
            continue  # the embeddings have no bias
        table = weights[theirs].astype(np.float32)
        kind = gguf.GGMLQuantizationType.Q4_0 if table.ndim == 2 else gguf.GGMLQuantizationType.F32
        file.add_tensor(ours, gguf.quants.quantize(table, kind), raw_dtype=kind)
    file.write_header_to_file()
    file.write_kv_data_to_file()
    file.write_tensors_to_file()
    file.close()


if __name__ == "__main__":
    main(*sys.argv[1:])
