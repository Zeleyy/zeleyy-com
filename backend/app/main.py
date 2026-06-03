from fastapi import FastAPI
from config import app_config
from app import setup_app

app_config.path.setup_folders()

app = FastAPI()

setup_app(app)