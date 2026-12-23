"""Other websites must not be able to use the backend through the user's browser."""

import pytest
from starlette.testclient import TestClient

import splatmaker_mcp.__main__ as main_mod

FOREIGN = [
    "https://evil.example.com",
    "http://evil",
    "null",
    "http://localhost.evil.com",
    "http://127.0.0.1:11092.evil.com",
    "http://localhost:3000",
]
OWN = [
    "http://127.0.0.1:11092",
    "http://localhost:11092",
    "http://127.0.0.1:11091",
    "http://localhost:11091",
    "tauri://localhost",
    "http://tauri.localhost",
    "https://tauri.localhost",
]
MCP_INIT = {
    "jsonrpc": "2.0",
    "id": 1,
    "method": "initialize",
    "params": {
        "protocolVersion": "2025-06-18",
        "capabilities": {},
        "clientInfo": {"name": "test", "version": "0"},
    },
}


@pytest.fixture
def shutdowns(monkeypatch):
    """Counts shutdowns instead of ending the test process."""
    calls = []

    async def fake_shutdown(*args, **kwargs):
        calls.append(1)

    monkeypatch.setattr(main_mod, "_do_shutdown", fake_shutdown)
    return calls


@pytest.fixture
def client(shutdowns):
    with TestClient(main_mod.build_http_app(), base_url="http://127.0.0.1:11091") as c:
        yield c


def _mcp_initialize(client, **headers):
    return client.post(
        "/mcp",
        json=MCP_INIT,
        headers={"Accept": "application/json, text/event-stream", **headers},
    )


@pytest.mark.parametrize("origin", FOREIGN)
def test_foreign_origin_gets_no_cors_grant(client, origin):
    r = client.options(
        "/api/shutdown",
        headers={"Origin": origin, "Access-Control-Request-Method": "POST"},
    )
    assert "access-control-allow-origin" not in r.headers


@pytest.mark.parametrize("origin", FOREIGN)
def test_foreign_simple_post_has_no_effect(client, shutdowns, origin):
    """CORS does not stop a simple POST from reaching the server; this must."""
    r = client.post("/api/shutdown", headers={"Origin": origin, "Content-Type": "text/plain"})
    assert shutdowns == []
    assert r.status_code == 403


@pytest.mark.parametrize("origin", FOREIGN)
def test_foreign_origin_cannot_use_mcp(client, origin):
    assert _mcp_initialize(client, Origin=origin).status_code == 403


@pytest.mark.parametrize("origin", OWN)
def test_own_origins_work(client, origin):
    r = client.get("/api/health", headers={"Origin": origin})
    assert r.status_code == 200
    assert r.headers["access-control-allow-origin"] == origin
    assert _mcp_initialize(client, Origin=origin).status_code == 200


def test_clients_without_origin_work(client, shutdowns):
    assert _mcp_initialize(client).status_code == 200
    assert client.post("/api/shutdown").status_code == 200
    assert shutdowns == [1]


def test_refused_requests_are_in_the_request_log(client):
    client.get("/api/status", headers={"Origin": "https://refused.example.com"})
    log = client.get("/api/v1/request-log").json()
    entries = next(v for v in log.values() if isinstance(v, list))
    assert [e["status"] for e in entries if e["origin"] == "https://refused.example.com"] == [403]


def test_backend_on_another_port_accepts_that_port(shutdowns):
    with TestClient(main_mod.build_http_app(port=11284)) as c:
        own = c.get("/api/health", headers={"Origin": "http://127.0.0.1:11284"})
        assert own.status_code == 200


def test_extra_origins_are_opt_in(shutdowns, monkeypatch):
    monkeypatch.setenv("SPLATMAKER_ALLOWED_ORIGINS", "http://goliath:11092, http://nas:11092")
    with TestClient(main_mod.build_http_app()) as c:
        for origin in ("http://goliath:11092", "http://nas:11092"):
            assert c.get("/api/health", headers={"Origin": origin}).status_code == 200
        r = c.get("/api/health", headers={"Origin": "http://other:11092"})
        assert r.status_code == 403
