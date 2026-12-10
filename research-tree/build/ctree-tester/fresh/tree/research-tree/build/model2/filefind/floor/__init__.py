"""The floor: the eight plain baselines (plan rows C45, C46; spec M1 "The floor"). Each is one order of the files of a
question's tree, read from the stores; every model is read against them."""
from .baselines import (BASELINES, Question, counting, frozen_similarity, import_neighbours, named_files, rank,
                        recently_changed, run_all, same_folder, text_search, trace_files)

__all__ = ["BASELINES", "Question", "counting", "recently_changed", "same_folder", "import_neighbours", "text_search",
           "named_files", "trace_files", "frozen_similarity", "rank", "run_all"]
