"""Small builders shared by the evaluation tests (test utilities, not package code)."""
from filefind.eval.design import Design, Obs, Repo


def repo(rid, cluster, stratum, p_incl=1.0, group="valid", depth="git", p_depth=1.0):
    return Repo(rid, cluster, stratum, p_incl, group, depth, p_depth)


def four_cluster_design():
    """The draw of the hand cases: stratum S1 holds k1, k2 (valid) and k3 (train); S2 holds k4, k5 (valid).
    p_incl 0.5 in S1 and 0.25 in S2. Share of S1's clusters in valid 2/3, of S2's 1.
    Repository weights: S1 1/(0.5 x 2/3) = 3; S2 1/(0.25 x 1) = 4."""
    repos = {r.repo_id: r for r in [
        repo("gh-1", "k1", "S1", 0.5), repo("gh-2", "k2", "S1", 0.5), repo("gh-3", "k3", "S1", 0.5, "train"),
        repo("gh-4", "k4", "S2", 0.25), repo("gh-5", "k5", "S2", 0.25)]}
    return Design.for_group(repos, "valid")


def o(qid, rid, value, kind="change", tier="C1", n_in_unit=1, p_draw=1.0):
    return Obs(qid, rid, kind, tier, n_in_unit, p_draw, value)


def even_design(strata=("S1", "S2"), per=2, group="valid"):
    """Equal weights: every repository p_incl 1, every drawn cluster in `group`."""
    repos = {}
    n = 0
    for s in strata:
        for _ in range(per):
            n += 1
            repos[f"gh-{n}"] = repo(f"gh-{n}", f"k{n}", s, 1.0, group)
    return repos
