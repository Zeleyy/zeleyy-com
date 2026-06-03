from fastapi import FastAPI
from starlette.staticfiles import StaticFiles
from pathlib import Path

from .api import setup_api

BASE_DIR = Path(__file__).resolve().parent.parent

def setup_app(app: FastAPI):
    app.mount("/static", StaticFiles(directory="static"), name="static")
    app.mount("/data", StaticFiles(directory="storage/public"), name="public_data")
    setup_api(app)