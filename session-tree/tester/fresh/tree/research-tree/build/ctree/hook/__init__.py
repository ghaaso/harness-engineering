"""The hook at the act (piece 1.2): delivery, the refusal of a checkable binding, the read cut, the read-event log and
the manifest from the session's transcript. Runs in ctree-counts:1 (the daemon); the host calls it through bridge.sh.
See NOTES-1.2.md."""
from .core import CAP, Config, handle

__all__ = ["CAP", "Config", "handle"]
