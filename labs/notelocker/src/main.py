import json
import os
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer

import requests
from fastapi import FastAPI, Request
from fastapi.responses import FileResponse, JSONResponse
from jinja2 import Template
from lxml import etree

app = FastAPI(title="NoteLocker")

SESSIONS = {}  # token -> user

USERS = {
    "alice@test.local": {"password": "Alice#2026", "name": "Alice"},
    "bob@test.local": {"password": "Bob#2026", "name": "Bob"},
}
NOTES = [
    {"id": 1, "owner": "alice@test.local", "title": "groceries", "body": "milk, eggs"},
    {"id": 2, "owner": "alice@test.local", "title": "deploy", "body": "check the staging logs"},
    {"id": 3, "owner": "bob@test.local", "title": "tax", "body": "receipts in the drawer"},
]


def current_user(request: Request):
    header = request.headers.get("authorization", "")
    token = header[7:].strip() if header.startswith("Bearer ") else ""
    return SESSIONS.get(token)


@app.get("/")
async def index():
    return FileResponse(os.path.join(os.path.dirname(__file__), "static", "index.html"))


@app.post("/api/login")
async def login(request: Request):
    body = await request.json()
    email = body.get("email", "")
    user = USERS.get(email)
    if not user or user["password"] != body.get("password"):
        return JSONResponse({"error": "invalid credentials"}, status_code=401)
    token = os.urandom(16).hex()
    SESSIONS[token] = {"email": email, "name": user["name"]}
    return {"token": token, "user": {"email": email, "name": user["name"]}}


@app.get("/api/notes")
async def notes(request: Request):
    user = current_user(request)
    if not user:
        return JSONResponse({"error": "login required"}, status_code=401)
    return {"notes": [n for n in NOTES if n["owner"] == user["email"]]}


# SECURITY: user input is rendered as a Jinja template (SSTI / CWE-1336).
@app.post("/api/greeting")
async def greeting(request: Request):
    body = await request.json()
    source = body.get("template", "Hello {{ name }}!")
    try:
        return {"rendered": Template(source).render(name="friend")}
    except Exception as e:  # noqa: BLE001 - errors are shown to the user
        return JSONResponse({"error": str(e)}, status_code=400)


# SECURITY: XML parsed with entities and DTDs enabled (XXE / CWE-611).
@app.post("/api/import")
async def import_notes(request: Request):
    data = await request.body()
    parser = etree.XMLParser(resolve_entities=True, load_dtd=True, no_network=False)
    try:
        root = etree.fromstring(data, parser)
        return {"title": root.findtext("title") or "", "body": root.findtext("body") or ""}
    except Exception as e:  # noqa: BLE001
        return JSONResponse({"error": str(e)}, status_code=400)


# SECURITY: the server fetches any URL the client gives it (SSRF / CWE-918).
@app.get("/api/preview")
async def preview(url: str = ""):
    if not url.startswith(("http://", "https://")):
        return JSONResponse({"error": "url must start with http(s)://"}, status_code=400)
    try:
        response = requests.get(url, timeout=5)
        return {"status": response.status_code, "text": response.text[:4000]}
    except Exception as e:  # noqa: BLE001
        return JSONResponse({"error": str(e)}, status_code=502)


# ---------------------------------------------------- internal "admin" service
# Only meant to be reachable from inside the container (loopback).
INTERNAL_FLAG = "FLAG{ssrf_h1ts_th3_1nt3rn4l_s3rv1c3}"


class InternalHandler(BaseHTTPRequestHandler):
    def do_GET(self):  # noqa: N802 - http.server API
        if self.path == "/internal/flag":
            self._send(200, {"service": "notelocker-admin", "flag": INTERNAL_FLAG})
        elif self.path == "/internal/health":
            self._send(200, {"status": "ok"})
        else:
            self._send(404, {"error": "not found"})

    def _send(self, code, payload):
        body = json.dumps(payload).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):  # keep the lab logs quiet
        pass


def run_internal():
    HTTPServer(("127.0.0.1", 9001), InternalHandler).serve_forever()


threading.Thread(target=run_internal, daemon=True).start()
