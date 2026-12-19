"""The scrubber on hand-made strings (KS 5.4). Every value below is synthetic."""
from lookup.scrub import Scrubber

S = Scrubber()

REDACTED = [
    ("postgresql+asyncpg://app:hunter2pw@db.local:5432/x", "hunter2pw"),
    ("Authorization: Bearer abcdefghij0123456789", "abcdefghij0123456789"),
    ("curl -H 'X-Ops-Proxy-Token: 9f8e7d6c5b4a'", "9f8e7d6c5b4a"),
    ("tok eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0.c2lnbmF0dXJlXzEyMw end", "eyJhbGciOiJIUzI1NiJ9"),
    ("push with ghp_" + "a1B2" * 9, "a1B2a1B2"),
    ("key sk-ant-" + "x9" * 15, "x9x9x9"),
    ("AKIAABCDEFGHIJKLMNOP", "AKIAABCDEFGHIJKLMNOP"),
    ("DB_PASSWORD=s3cr3t-value", "s3cr3t-value"),
    ('{"api_key": "zz-998877-qq"}', "zz-998877-qq"),
    ("mail owner.name+x@example.co.uk now", "owner.name"),
    ("call +92 300 1234567 or 0321-7654321", "1234567"),
    ("cnic 42101-1234567-1", "42101-1234567-1"),
    ("open /Users/someone/Repos/x/a.py and C:\\Users\\someone\\x", "someone"),
    ("-----BEGIN RSA PRIVATE KEY-----\nMIIEow\n-----END RSA PRIVATE KEY-----", "MIIEow"),
]

SURVIVES = [  # identifiers and codes the lookup needs (KS 5.4's must-survive group)
    "ERR_CRYPTO_TIMING_SAFE_EQUAL_LENGTH",
    "EAS_BUILD_UNKNOWN_GRADLE_ERROR at > Task :app:bundleReleaseJsAndAssets FAILED",
    "def create_access_token(user): return jwt.encode(payload)",
    "token_version = 3",
    "token = get_token()",
    'password = request.form["password"]',
    "verify_pin(user, pin) in backend/app/auth.py:42",
    "commit 1650a011c3d4e5f60718293a4b5c6d7e8f901234",
    "KeyError: 'client_id' line 12",
    "uuid 123e4567-e89b-12d3-a456-426614174000",
]


def test_each_rule_redacts():
    for text, secret in REDACTED:
        out = S(text)
        assert secret not in out, (text, out)
        assert "<" in out


def test_identifiers_and_codes_survive():
    for text in SURVIVES:
        assert S(text) == text


def test_same_input_same_output_and_placeholders_are_stable():
    t = "a@example.com b@example.com /Users/x/y"
    assert S(t) == S(t) == "<email> <email> /Users/<user>/y"
    assert S(S(t)) == S(t)


def test_live_secrets_from_env_and_dotenv(tmp_path):
    (tmp_path / ".env").write_text("export SENTRY_DSN='plainvalue-0001'\nPORT=8000\n# GITHUB_TOKEN=commented\n")
    s = Scrubber.from_env({"MY_API_KEY": "abc123def456", "HOME": "/home/u", "SHORT_TOKEN": "abc"}, str(tmp_path))
    out = s("x abc123def456 y plainvalue-0001 z 8000 abc commented")
    assert "abc123def456" not in out and "plainvalue-0001" not in out
    assert " 8000 " in out and " abc " in out and "commented" in out  # not secret-named, too short, or a comment


def test_known_miss_names_and_addresses():
    """Documented limit (KS 5.4): a name and a street address are not detected."""
    t = "customer Muhammad Arif Khan, House 12, Block 5, Gulshan-e-Iqbal, Karachi"
    assert S(t) == t
