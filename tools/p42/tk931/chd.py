"""TK-931: CryptoHFTData S3 access (binance_futures liquidations). Key from env CRYPTOHFTDATA_API_KEY (never printed)."""
import io, json, os, time, threading, urllib.request
import boto3, botocore.config, zstandard, pyarrow.parquet as pq

_lock = threading.Lock()
_state = {"client": None, "exp": 0.0}
BUCKET = "cryptohftdata-processed"


def _new_client():
    req = urllib.request.Request("https://api.cryptohftdata.com/v1/s3-credentials", method="POST",
                                 headers={"X-API-Key": os.environ["CRYPTOHFTDATA_API_KEY"]})
    d = json.load(urllib.request.urlopen(req, timeout=60))
    c = d["credentials"]
    cl = boto3.client("s3", endpoint_url=d["endpoint"], region_name=d.get("region", "auto"),
                      aws_access_key_id=c["access_key_id"], aws_secret_access_key=c["secret_access_key"],
                      aws_session_token=c["session_token"],
                      config=botocore.config.Config(max_pool_connections=128, retries={"max_attempts": 8, "mode": "standard"}))
    return cl, time.time() + d.get("expires_in", 14400) - 900


def client():
    with _lock:
        if _state["client"] is None or time.time() > _state["exp"]:
            _state["client"], _state["exp"] = _new_client()
        return _state["client"]


def list_hour(prefix):
    """All keys under e.g. 'binance_futures/2025-10-10/21/' -> {key: size}."""
    out, tok = {}, None
    while True:
        kw = dict(Bucket=BUCKET, Prefix=prefix, MaxKeys=1000)
        if tok:
            kw["ContinuationToken"] = tok
        r = client().list_objects_v2(**kw)
        for o in r.get("Contents", []):
            out[o["Key"]] = o["Size"]
        if not r.get("IsTruncated"):
            return out
        tok = r["NextContinuationToken"]


def read_table(key):
    b = client().get_object(Bucket=BUCKET, Key=key)["Body"].read()
    if b[:4] == b"\x28\xb5\x2f\xfd":  # outer zstd wrapper
        b = zstandard.ZstdDecompressor().stream_reader(io.BytesIO(b)).read()
    return pq.read_table(io.BytesIO(b))
