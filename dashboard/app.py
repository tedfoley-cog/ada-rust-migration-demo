"""Migration Dashboard — FastAPI application.

Serves a real-time migration status dashboard that auto-refreshes
every 2 seconds.  State is read from dashboard/state.json, which
Devin updates as modules are migrated.

Usage:
    uvicorn dashboard.app:app --host 0.0.0.0 --port 5000 --reload
"""

import json
from pathlib import Path

from fastapi import FastAPI, Request
from fastapi.responses import HTMLResponse
from fastapi.templating import Jinja2Templates

app = FastAPI(title="Ada-to-Rust Migration Dashboard")

BASE_DIR = Path(__file__).resolve().parent
templates = Jinja2Templates(directory=str(BASE_DIR / "templates"))
STATE_FILE = BASE_DIR / "state.json"


def load_state() -> dict:
    """Load the current migration state from disk."""
    if STATE_FILE.exists():
        with open(STATE_FILE) as f:
            return json.load(f)
    return {"status": "idle", "modules": [], "migration_percent": 0}


@app.get("/", response_class=HTMLResponse)
async def index(request: Request):
    state = load_state()
    return templates.TemplateResponse(
        "index.html",
        {"request": request, "state": state},
    )


@app.get("/api/state")
async def api_state():
    return load_state()
