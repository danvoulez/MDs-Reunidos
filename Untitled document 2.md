Okay, this is a fantastic and ambitious challenge\! Let's build this enterprise-grade VoulezVous.TV backend.

This will be a comprehensive setup. Due to the sheer volume of code and configuration, I'll provide the structure and key implementations. You'll need to copy and paste these into the respective files.

\*\*First, let's generate the placeholder video files:\*\*

\`\`\`bash  
\# Create a dummy audio file (replace with actual tribal audio later)  
ffmpeg \-f lavfi \-i "anoisesrc=d=60:c=pink:r=48000" \-acodec libmp3lame \-ab 128k dummy\_tribal\_audio.mp3

\# Generate sample.mp4 (21 minutes, 720p)  
ffmpeg \-f lavfi \-i "color=c=blue:s=1280x720:d=1260,format=yuv420p" \-f lavfi \-i "sine=frequency=440:duration=1260" \-c:v libx264 \-c:a aac \-shortest sample.mp4

\# Generate fallback.mp4 (10 seconds loop, can be simpler)  
ffmpeg \-f lavfi \-i "color=c=gray:s=640x360:d=10,format=yuv420p" \-f lavfi \-i "sine=frequency=220:duration=10" \-c:v libx264 \-c:a aac \-shortest fallback.mp4

\# You would then upload these to relevant MinIO buckets or place fallback.mp4 in a static directory.  
\# For this setup, we'll aim to have \`sample.mp4\` uploaded to \`ready/\` by an initial seeding script or manual process.  
\# \`fallback.mp4\` will be assumed to be in the \`ready/\` bucket as well for simplicity or served from a static path if the API Gateway handles it.  
\`\`\`

I'll structure the response by providing the content for each file.

\*\*Create the main directory structure first:\*\*

\`\`\`bash  
mkdir \-p voulezvous-tv/charts/voulezvous-tv/templates  
mkdir \-p voulezvous-tv/iac  
mkdir \-p voulezvous-tv/api-gateway/routers  
mkdir \-p voulezvous-tv/api-gateway/models  
mkdir \-p voulezvous-tv/api-gateway/services  
mkdir \-p voulezvous-tv/api-gateway/tests  
mkdir \-p voulezvous-tv/api-gateway/static \# For fallback if served by API Gateway  
mkdir \-p voulezvous-tv/ingest-worker/tasks  
mkdir \-p voulezvous-tv/ingest-worker/tests  
mkdir \-p voulezvous-tv/scheduler-beat  
mkdir \-p voulezvous-tv/transcoder  
mkdir \-p voulezvous-tv/shared  
mkdir \-p voulezvous-tv/.github/workflows  
mkdir \-p voulezvous-tv/db/migrations/versions \# For Alembic

\# Copy generated fallback.mp4 (optional if serving from MinIO)  
\# cp fallback.mp4 voulezvous-tv/api-gateway/static/  
\`\`\`

Now, let's populate the files.

\---  
\*\*\`voulezvous-tv/shared/settings.py\`\*\*  
\---  
\`\`\`python  
from pydantic\_settings import BaseSettings  
from functools import lru\_cache

class Settings(BaseSettings):  
    \# General  
    APP\_NAME: str \= "VoulezVous.TV"  
    LOG\_LEVEL: str \= "INFO"

    \# PostgreSQL  
    POSTGRES\_SERVER: str \= "localhost"  
    POSTGRES\_PORT: int \= 5432  
    POSTGRES\_USER: str \= "voulezvous"  
    POSTGRES\_PASSWORD: str \= "voulezvous"  
    POSTGRES\_DB: str \= "voulezvous\_db"  
    DATABASE\_URL: str \= f"postgresql+asyncpg://{POSTGRES\_USER}:{POSTGRES\_PASSWORD}@{POSTGRES\_SERVER}:{POSTGRES\_PORT}/{POSTGRES\_DB}"  
    SYNC\_DATABASE\_URL: str \= f"postgresql://{POSTGRES\_USER}:{POSTGRES\_PASSWORD}@{POSTGRES\_SERVER}:{POSTGRES\_PORT}/{POSTGRES\_DB}"

    \# Redis  
    REDIS\_HOST: str \= "localhost"  
    REDIS\_PORT: int \= 6379  
    REDIS\_DB: int \= 0  
    REDIS\_URL: str \= f"redis://{REDIS\_HOST}:{REDIS\_PORT}/{REDIS\_DB}"

    \# MinIO (S3 Compatible)  
    MINIO\_ENDPOINT: str \= "localhost:9000"  
    MINIO\_ACCESS\_KEY: str \= "minioadmin"  
    MINIO\_SECRET\_KEY: str \= "minioadmin"  
    MINIO\_USE\_SSL: bool \= False  
    MINIO\_BUCKET\_RAW: str \= "raw"  
    MINIO\_BUCKET\_READY: str \= "ready"  
    MINIO\_BUCKET\_AUDIO: str \= "audio" \# For tribal audio tracks

    \# API Gateway  
    API\_GATEWAY\_HOST: str \= "0.0.0.0"  
    API\_GATEWAY\_PORT: int \= 8000  
    API\_BEARER\_TOKEN: str \= "SUPER\_SECRET\_TOKEN\_CHANGE\_ME" \# For /upload and /command

    \# Transcoder  
    TRANSCODER\_HOST: str \= "transcoder"  
    TRANSCODER\_PORT: int \= 8002  
    TRANSCODER\_URL: str \= f"http://{TRANSCODER\_HOST}:{TRANSCODER\_PORT}"

    \# CDN  
    CDN\_BASE\_URL: str \= "http://localhost:9000" \# Points to MinIO for local dev, change for CloudFront/R2  
    \# Example for CloudFront: CDN\_BASE\_URL: str \= "https://d123xyz.cloudfront.net"

    \# Scheduler  
    SCHEDULER\_REPEAT\_WINDOW\_HOURS: int \= 24 \# Don't repeat video within this window

    \# Fallback video  
    FALLBACK\_VIDEO\_S3\_KEY: str \= "fallback.mp4" \# Assumed to be in MINIO\_BUCKET\_READY

    \# LLM Command (placeholder)  
    LLM\_API\_URL: str \= "http://localhost:11434/api/generate" \# Example Ollama URL  
    LLM\_API\_KEY: str | None \= None  
    LLM\_MODEL\_NAME: str \= "llama3" \# Example model

    \# Alerting  
    SLACK\_WEBHOOK\_URL: str | None \= None  
    ALERT\_EMAIL\_TO: str | None \= None  
    SMTP\_HOST: str | None \= None  
    SMTP\_PORT: int \= 587  
    SMTP\_USER: str | None \= None  
    SMTP\_PASSWORD: str | None \= None  
    SMTP\_SENDER\_EMAIL: str | None \= None

    \# JWT (if needed for more granular auth, currently using simple bearer)  
    \# JWT\_SECRET\_KEY: str \= "another\_secret"  
    \# JWT\_ALGORITHM: str \= "HS256"  
    \# JWT\_ACCESS\_TOKEN\_EXPIRE\_MINUTES: int \= 30

    class Config:  
        env\_file \= ".env"  
        env\_file\_encoding \= "utf-8"  
        extra \= "ignore"

@lru\_cache()  
def get\_settings():  
    return Settings()

settings \= get\_settings()  
\`\`\`

\---  
\*\*\`voulezvous-tv/shared/logger.py\`\*\*  
\---  
\`\`\`python  
import sys  
import logging  
from loguru import logger  
from .settings import settings

class InterceptHandler(logging.Handler):  
    def emit(self, record):  
        \# Get corresponding Loguru level if it exists  
        try:  
            level \= logger.level(record.levelname).name  
        except ValueError:  
            level \= record.levelno

        \# Find caller from where originated the logged message  
        frame, depth \= logging.currentframe(), 2  
        while frame.f\_code.co\_filename \== logging.\_\_file\_\_:  
            frame \= frame.f\_back  
            depth \+= 1

        logger.opt(depth=depth, exception=record.exc\_info).log(  
            level, record.getMessage()  
        )

def setup\_logging():  
    \# Intercept standard logging  
    logging.basicConfig(handlers=\[InterceptHandler()\], level=0, force=True)

    logger.remove() \# Remove default handler  
    logger.add(  
        sys.stderr,  
        level=settings.LOG\_LEVEL.upper(),  
        format="{time:YYYY-MM-DD HH:mm:ss.SSS} | {level: \<8} | {name}:{function}:{line} \- {message}",  
        colorize=True,  
        serialize=False, \# Set to True for JSON logs in production if not handled by Promtail/Fluentd  
    )  
    \# Example for JSON logging:  
    \# logger.add(  
    \#     sys.stderr,  
    \#     level=settings.LOG\_LEVEL.UPPER(),  
    \#     format="{message}", \# Loguru will handle the JSON structure  
    \#     serialize=True  
    \# )  
    return logger

\# Initialize logger once  
log \= setup\_logging()

\# Example usage:  
\# from shared.logger import log  
\# log.info("This is an info message")  
\# log.error("This is an error message with details", extra={"details": "some context"})  
\`\`\`

\---  
\*\*\`voulezvous-tv/shared/utils.py\`\*\*  
\---  
\`\`\`python  
import hashlib  
import re  
from datetime import datetime, timedelta, timezone

def generate\_file\_hash(file\_path: str, block\_size: int \= 65536\) \-\> str:  
    """Generates SHA256 hash of a file."""  
    sha256 \= hashlib.sha256()  
    with open(file\_path, "rb") as f:  
        for block in iter(lambda: f.read(block\_size), b""):  
            sha256.update(block)  
    return sha256.hexdigest()

def get\_utc\_now() \-\> datetime:  
    return datetime.now(timezone.utc)

def slugify(text: str) \-\> str:  
    """  
    Convert a string to a slug.  
    Removes special characters, converts to lowercase, and replaces spaces with hyphens.  
    """  
    text \= re.sub(r"\[^\\w\\s-\]", "", text).strip().lower()  
    text \= re.sub(r"\[-\\s\]+", "-", text)  
    return text

\# Example for bearer token check (can be a dependency in FastAPI)  
from fastapi import HTTPException, Security, status  
from fastapi.security import HTTPBearer, HTTPAuthorizationCredentials  
from .settings import settings

security \= HTTPBearer()

async def verify\_token(credentials: HTTPAuthorizationCredentials \= Security(security)):  
    if credentials.scheme \!= "Bearer" or credentials.credentials \!= settings.API\_BEARER\_TOKEN:  
        raise HTTPException(  
            status\_code=status.HTTP\_403\_FORBIDDEN,  
            detail="Invalid or missing Bearer token",  
        )  
    return True \# Token is valid  
\`\`\`

\---  
\*\*\`voulezvous-tv/api-gateway/models/\_\_init\_\_.py\`\*\* (empty for now, used for SQLAlchemy models later)  
\---

\---  
\*\*\`voulezvous-tv/api-gateway/models/video.py\`\*\* (SQLAlchemy models)  
\---  
\`\`\`python  
from sqlalchemy import Column, Integer, String, DateTime, Float, Enum as SAEnum, Boolean  
from sqlalchemy.orm import declarative\_base  
from sqlalchemy.sql import func  
import enum

Base \= declarative\_base()

class VideoStatus(str, enum.Enum):  
    PENDING \= "pending"  
    PROCESSING \= "processing"  
    VALIDATING \= "validating"  
    MIXING \= "mixing"  
    TRANSCODING \= "transcoding"  
    PUBLISHING \= "publishing"  
    READY \= "ready"  
    FAILED \= "failed"

class Video(Base):  
    \_\_tablename\_\_ \= "videos"

    id \= Column(Integer, primary\_key=True, index=True)  
    original\_filename \= Column(String, nullable=False)  
    s3\_key\_raw \= Column(String, unique=True, nullable=False)  
    s3\_key\_720p \= Column(String, unique=True, nullable=True)  
    s3\_key\_1080p \= Column(String, unique=True, nullable=True)  
      
    file\_hash\_raw \= Column(String, unique=True, nullable=True) \# Hash of the raw uploaded file  
      
    duration\_seconds \= Column(Float, nullable=True)  
    width \= Column(Integer, nullable=True)  
    height \= Column(Integer, nullable=True)  
      
    status \= Column(SAEnum(VideoStatus), default=VideoStatus.PENDING, nullable=False)  
    error\_message \= Column(String, nullable=True)  
      
    uploaded\_at \= Column(DateTime(timezone=True), server\_default=func.now())  
    processed\_at \= Column(DateTime(timezone=True), nullable=True)  
    last\_played\_at \= Column(DateTime(timezone=True), nullable=True) \# Used by scheduler

class PlayHistory(Base): \# For scheduler to avoid recent repeats  
    \_\_tablename\_\_ \= "play\_history"  
    id \= Column(Integer, primary\_key=True, index=True)  
    video\_id \= Column(Integer, nullable=False) \# Could be ForeignKey('videos.id') if needed  
    played\_at \= Column(DateTime(timezone=True), server\_default=func.now())  
\`\`\`

\---  
\*\*\`voulezvous-tv/api-gateway/database.py\`\*\* (Database connection setup for FastAPI)  
\---  
\`\`\`python  
from sqlalchemy.ext.asyncio import create\_async\_engine, AsyncSession  
from sqlalchemy.orm import sessionmaker  
from shared.settings import settings  
from contextlib import asynccontextmanager

\# Async engine  
engine \= create\_async\_engine(settings.DATABASE\_URL, echo=False) \# Set echo=True for SQL logging

\# Async session factory  
AsyncSessionLocal \= sessionmaker(  
    autocommit=False, autoflush=False, bind=engine, class\_=AsyncSession  
)

\# Dependency to get DB session  
async def get\_db():  
    async with AsyncSessionLocal() as session:  
        yield session

\# For Alembic and sync operations (like Celery tasks if they need DB access directly)  
from sqlalchemy import create\_engine  
sync\_engine \= create\_engine(settings.SYNC\_DATABASE\_URL, echo=False)  
SyncSessionLocal \= sessionmaker(autocommit=False, autoflush=False, bind=sync\_engine)

def get\_sync\_db():  
    db \= SyncSessionLocal()  
    try:  
        yield db  
    finally:  
        db.close()

\# Context manager for sync sessions  
@asynccontextmanager  
async def get\_sync\_db\_context():  
    db \= SyncSessionLocal()  
    try:  
        yield db  
    finally:  
        db.close()  
\`\`\`

\---  
\*\*\`voulezvous-tv/db/migrations/env.py\`\*\* (Alembic env setup)  
\---  
\`\`\`python  
from logging.config import fileConfig

from sqlalchemy import engine\_from\_config  
from sqlalchemy import pool

from alembic import context

\# this is the Alembic Config object, which provides  
\# access to the values within the .ini file in use.  
config \= context.config

\# Interpret the config file for Python logging.  
\# This line sets up loggers basically.  
if config.config\_file\_name is not None:  
    fileConfig(config.config\_file\_name)

\# add your model's MetaData object here  
\# for 'autogenerate' support  
\# from myapp import mymodel  
\# target\_metadata \= mymodel.Base.metadata  
\# Assuming your models are in api-gateway/models/video.py and Base is defined there  
import sys  
import os  
sys.path.append(os.path.join(os.path.dirname(\_\_file\_\_), '..', '..')) \# Add project root to path  
from api\_gateway.models.video import Base as VideoBaseModel \# Ensure this path is correct  
target\_metadata \= VideoBaseModel.metadata

\# other values from the config, defined by the needs of env.py,  
\# can be acquired:  
\# my\_important\_option \= config.get\_main\_option("my\_important\_option")  
\# ... etc.  
from shared.settings import settings  
config.set\_main\_option('sqlalchemy.url', settings.SYNC\_DATABASE\_URL)

def run\_migrations\_offline() \-\> None:  
    """Run migrations in 'offline' mode.

    This configures the context with just a URL  
    and not an Engine, though an Engine is acceptable  
    here as well.  By skipping the Engine creation  
    we don't even need a DBAPI to be available.

    Calls to context.execute() here emit the given string to the  
    script output.

    """  
    url \= config.get\_main\_option("sqlalchemy.url")  
    context.configure(  
        url=url,  
        target\_metadata=target\_metadata,  
        literal\_binds=True,  
        dialect\_opts={"paramstyle": "named"},  
    )

    with context.begin\_transaction():  
        context.run\_migrations()

def run\_migrations\_online() \-\> None:  
    """Run migrations in 'online' mode.

    In this scenario we need to create an Engine  
    and associate a connection with the context.

    """  
    connectable \= engine\_from\_config(  
        config.get\_section(config.config\_ini\_section, {}),  
        prefix="sqlalchemy.",  
        poolclass=pool.NullPool,  
    )

    with connectable.connect() as connection:  
        context.configure(  
            connection=connection, target\_metadata=target\_metadata  
        )

        with context.begin\_transaction():  
            context.run\_migrations()

if context.is\_offline\_mode():  
    run\_migrations\_offline()  
else:  
    run\_migrations\_online()

\`\`\`  
\*\*To initialize Alembic (run this once in \`voulezvous-tv/\`):\*\*  
\`alembic \-c db/alembic.ini init db/migrations\`  
Then replace the generated \`env.py\` with the one above.  
You'll also need an \`alembic.ini\` in \`voulezvous-tv/db/\`.

\---  
\*\*\`voulezvous-tv/db/alembic.ini\`\*\*  
\---  
\`\`\`ini  
\[alembic\]  
\# path to migration scripts  
script\_location \= db/migrations

\# template for migration file names  
\# file\_template \= %%(rev)s\_%%(slug)s

\# sys.path entries, comma separated  
\# prepend\_sys\_path \= .

\# timezone for dealing with datetime values from the database  
\# timezone \= UTC

\# logging configuration  
\[loggers\]  
keys \= root,sqlalchemy,alembic

\[handlers\]  
keys \= console

\[formatters\]  
keys \= generic

\[logger\_root\]  
level \= WARN  
handlers \= console  
qualname \=

\[logger\_sqlalchemy\]  
level \= WARN  
handlers \=  
qualname \= sqlalchemy.engine

\[logger\_alembic\]  
level \= INFO  
handlers \=  
qualname \= alembic

\[handler\_console\]  
class \= StreamHandler  
args \= (sys.stderr,)  
level \= NOTSET  
formatter \= generic

\[formatter\_generic\]  
format \= %(levelname)-5.5s \[%(name)s\] %(message)s  
datefmt \= %H:%M:%S  
\`\`\`  
\*\*After setting up Alembic, create an initial migration:\*\*  
\`alembic \-c db/alembic.ini revision \-m "create initial tables"\`  
Then edit the generated migration file in \`db/migrations/versions/\` to include \`op.create\_table\` calls for \`videos\` and \`play\_history\` based on your models. Or, if \`target\_metadata\` is correctly picked up by \`env.py\`, you can try:  
\`alembic \-c db/alembic.ini revision \-m "create\_video\_and\_play\_history\_tables" \--autogenerate\`

\---  
\*\*\`voulezvous-tv/ingest-worker/celery\_app.py\`\*\* (Common Celery app setup)  
\---  
\`\`\`python  
from celery import Celery  
from shared.settings import settings  
from shared.logger import log \# Use pre-configured Loguru

\# Initialize Celery  
celery\_app \= Celery(  
    "voulezvous\_worker",  
    broker=settings.REDIS\_URL,  
    backend=settings.REDIS\_URL, \# Using Redis as result backend too  
    include=\[  
        "ingest\_worker.tasks.download",  
        "ingest\_worker.tasks.validate",  
        "ingest\_worker.tasks.mix\_audio", \# Will call transcoder service  
        "ingest\_worker.tasks.publish",  
        \# Add other task modules here  
    \],  
)

celery\_app.conf.update(  
    task\_serializer="json",  
    accept\_content=\["json"\],  
    result\_serializer="json",  
    timezone="UTC",  
    enable\_utc=True,  
    worker\_prefetch\_multiplier=1, \# Process one task at a time per worker process for video tasks  
    task\_acks\_late=True, \# Acknowledge after task completion/failure  
    task\_reject\_on\_worker\_lost=True,  
)

\# Optional: if you need to access Django settings or other frameworks  
\# celery\_app.autodiscover\_tasks()

if \_\_name\_\_ \== "\_\_main\_\_":  
    celery\_app.start()  
\`\`\`

\---  
\*\*\`voulezvous-tv/ingest-worker/tasks/\_\_init\_\_.py\`\*\* (Empty)  
\---

\---  
\*\*\`voulezvous-tv/ingest-worker/tasks/download.py\`\*\*  
\---  
\`\`\`python  
import os  
import tempfile  
import boto3  
from botocore.client import Config  
from botocore.exceptions import ClientError

from ingest\_worker.celery\_app import celery\_app  
from shared.settings import settings  
from shared.logger import log  
from api\_gateway.models.video import Video, VideoStatus  
from api\_gateway.database import get\_sync\_db\_context \# For synchronous DB access in Celery

@celery\_app.task(name="tasks.download\_video", bind=True, max\_retries=3, default\_retry\_delay=60)  
async def download\_video\_task(self, video\_id: int, s3\_key\_raw: str):  
    log.info(f"Starting download for video\_id: {video\_id}, s3\_key\_raw: {s3\_key\_raw}")

    s3\_client \= boto3.client(  
        "s3",  
        endpoint\_url=f"{'https://' if settings.MINIO\_USE\_SSL else 'http://'}{settings.MINIO\_ENDPOINT}",  
        aws\_access\_key\_id=settings.MINIO\_ACCESS\_KEY,  
        aws\_secret\_access\_key=settings.MINIO\_SECRET\_KEY,  
        config=Config(signature\_version="s3v4"),  
        region\_name="us-east-1", \# MinIO default, can be anything  
    )

    temp\_dir \= tempfile.mkdtemp(prefix="voulezvous\_raw\_")  
    local\_raw\_file\_path \= os.path.join(temp\_dir, os.path.basename(s3\_key\_raw))

    try:  
        s3\_client.download\_file(  
            settings.MINIO\_BUCKET\_RAW, s3\_key\_raw, local\_raw\_file\_path  
        )  
        log.info(f"Successfully downloaded {s3\_key\_raw} to {local\_raw\_file\_path}")

        \# Update video status in DB  
        async with get\_sync\_db\_context() as db:  
            video \= db.query(Video).filter(Video.id \== video\_id).first()  
            if not video:  
                log.error(f"Video ID {video\_id} not found in DB during download task.")  
                \# Clean up temp file  
                if os.path.exists(local\_raw\_file\_path): os.remove(local\_raw\_file\_path)  
                if os.path.exists(temp\_dir): os.rmdir(temp\_dir)  
                return {"status": "error", "message": "Video not found"}  
            video.status \= VideoStatus.VALIDATING  
            db.commit()

        \# Proceed to validation task  
        from .validate import validate\_video\_task \# Import here to avoid circular deps  
        validate\_video\_task.delay(video\_id=video\_id, local\_raw\_file\_path=local\_raw\_file\_path, temp\_dir=temp\_dir)  
        return {"status": "success", "video\_id": video\_id, "local\_path": local\_raw\_file\_path, "temp\_dir": temp\_dir}

    except ClientError as e:  
        log.error(f"S3 download error for {s3\_key\_raw}: {e}")  
        async with get\_sync\_db\_context() as db:  
            video \= db.query(Video).filter(Video.id \== video\_id).first()  
            if video:  
                video.status \= VideoStatus.FAILED  
                video.error\_message \= f"S3 Download Error: {str(e)\[:250\]}"  
                db.commit()  
        \# Clean up temp file  
        if os.path.exists(local\_raw\_file\_path): os.remove(local\_raw\_file\_path)  
        if os.path.exists(temp\_dir): os.rmdir(temp\_dir)  
        raise self.retry(exc=e)  
    except Exception as e:  
        log.error(f"Unexpected error downloading video\_id {video\_id}: {e}")  
        async with get\_sync\_db\_context() as db:  
            video \= db.query(Video).filter(Video.id \== video\_id).first()  
            if video:  
                video.status \= VideoStatus.FAILED  
                video.error\_message \= f"Download Error: {str(e)\[:250\]}"  
                db.commit()  
        if os.path.exists(local\_raw\_file\_path): os.remove(local\_raw\_file\_path)  
        if os.path.exists(temp\_dir): os.rmdir(temp\_dir)  
        \# Not retrying for unexpected generic errors by default  
        return {"status": "error", "message": str(e)}

\`\`\`

\---  
\*\*\`voulezvous-tv/ingest-worker/tasks/validate.py\`\*\*  
\---  
\`\`\`python  
import subprocess  
import json  
import os  
from ingest\_worker.celery\_app import celery\_app  
from shared.logger import log  
from shared.settings import settings  
from api\_gateway.models.video import Video, VideoStatus  
from api\_gateway.database import get\_sync\_db\_context

MIN\_DURATION\_SECONDS \= 20 \* 60  \# 20 minutes  
MIN\_HEIGHT \= 720

@celery\_app.task(name="tasks.validate\_video", bind=True, max\_retries=1) \# Don't retry validation much  
async def validate\_video\_task(self, video\_id: int, local\_raw\_file\_path: str, temp\_dir: str):  
    log.info(f"Starting validation for video\_id: {video\_id}, path: {local\_raw\_file\_path}")

    try:  
        ffprobe\_cmd \= \[  
            "ffprobe",  
            "-v", "quiet",  
            "-print\_format", "json",  
            "-show\_format",  
            "-show\_streams",  
            local\_raw\_file\_path,  
        \]  
        process \= subprocess.run(ffprobe\_cmd, capture\_output=True, text=True, check=True)  
        metadata \= json.loads(process.stdout)

        video\_stream \= next((s for s in metadata.get("streams", \[\]) if s.get("codec\_type") \== "video"), None)  
          
        if not video\_stream:  
            raise ValueError("No video stream found")

        duration \= float(metadata.get("format", {}).get("duration", 0))  
        width \= int(video\_stream.get("width", 0))  
        height \= int(video\_stream.get("height", 0))

        valid \= True  
        error\_messages \= \[\]

        if duration \< MIN\_DURATION\_SECONDS:  
            valid \= False  
            error\_messages.append(f"Duration {duration:.2f}s is less than minimum {MIN\_DURATION\_SECONDS}s.")  
        if height \< MIN\_HEIGHT:  
            valid \= False  
            error\_messages.append(f"Height {height}p is less than minimum {MIN\_HEIGHT}p.")  
          
        async with get\_sync\_db\_context() as db:  
            video \= db.query(Video).filter(Video.id \== video\_id).first()  
            if not video:  
                log.error(f"Video ID {video\_id} not found in DB during validation.")  
                \# Clean up temp file  
                if os.path.exists(local\_raw\_file\_path): os.remove(local\_raw\_file\_path)  
                if os.path.exists(temp\_dir): os.rmdir(temp\_dir)  
                return {"status": "error", "message": "Video not found"}

            video.duration\_seconds \= duration  
            video.width \= width  
            video.height \= height

            if not valid:  
                video.status \= VideoStatus.FAILED  
                video.error\_message \= " ".join(error\_messages)  
                db.commit()  
                log.warning(f"Validation failed for video\_id {video\_id}: {video.error\_message}")  
                if os.path.exists(local\_raw\_file\_path): os.remove(local\_raw\_file\_path)  
                if os.path.exists(temp\_dir): os.rmdir(temp\_dir)  
                return {"status": "failed\_validation", "video\_id": video\_id, "errors": error\_messages}  
              
            video.status \= VideoStatus.MIXING \# Next step  
            db.commit()

        log.info(f"Validation successful for video\_id {video\_id}. Duration: {duration}s, Resolution: {width}x{height}")  
          
        \# Proceed to mix\_audio (which will call transcoder service)  
        from .mix\_audio import mix\_audio\_task \# Import here  
        mix\_audio\_task.delay(video\_id=video\_id, local\_raw\_file\_path=local\_raw\_file\_path, temp\_dir=temp\_dir)  
          
        return {"status": "success", "video\_id": video\_id, "metadata": {"duration": duration, "width": width, "height": height}}

    except subprocess.CalledProcessError as e:  
        error\_msg \= f"ffprobe error for {local\_raw\_file\_path}: {e.stderr}"  
        log.error(error\_msg)  
    except ValueError as e:  
        error\_msg \= f"Metadata parsing error for {local\_raw\_file\_path}: {e}"  
        log.error(error\_msg)  
    except Exception as e:  
        error\_msg \= f"Unexpected error validating video\_id {video\_id}: {e}"  
        log.error(error\_msg)

    \# Common error handling for exceptions caught above  
    async with get\_sync\_db\_context() as db:  
        video \= db.query(Video).filter(Video.id \== video\_id).first()  
        if video:  
            video.status \= VideoStatus.FAILED  
            video.error\_message \= str(error\_msg)\[:250\]  
            db.commit()  
    if os.path.exists(local\_raw\_file\_path): os.remove(local\_raw\_file\_path)  
    if os.path.exists(temp\_dir): os.rmdir(temp\_dir)  
    return {"status": "error", "message": str(error\_msg)}  
\`\`\`

\---  
\*\*\`voulezvous-tv/ingest-worker/tasks/mix\_audio.py\`\*\*  
\---  
\`\`\`python  
import os  
import random  
import httpx \# For calling transcoder service  
import tempfile  
import boto3  
from botocore.client import Config  
from botocore.exceptions import ClientError

from ingest\_worker.celery\_app import celery\_app  
from shared.settings import settings  
from shared.logger import log  
from api\_gateway.models.video import Video, VideoStatus  
from api\_gateway.database import get\_sync\_db\_context

async def get\_random\_audio\_track\_path(temp\_dir\_for\_audio: str) \-\> str | None:  
    """Downloads a random audio track from MINIO\_BUCKET\_AUDIO to a temporary path."""  
    s3\_client \= boto3.client(  
        "s3",  
        endpoint\_url=f"{'https://' if settings.MINIO\_USE\_SSL else 'http://'}{settings.MINIO\_ENDPOINT}",  
        aws\_access\_key\_id=settings.MINIO\_ACCESS\_KEY,  
        aws\_secret\_access\_key=settings.MINIO\_SECRET\_KEY,  
        config=Config(signature\_version="s3v4"),  
        region\_name="us-east-1",  
    )  
    try:  
        response \= s3\_client.list\_objects\_v2(Bucket=settings.MINIO\_BUCKET\_AUDIO)  
        if 'Contents' not in response or not response\['Contents'\]:  
            log.warning(f"No audio files found in bucket {settings.MINIO\_BUCKET\_AUDIO}")  
            return None  
          
        audio\_files \= \[obj\['Key'\] for obj in response\['Contents'\]\]  
        if not audio\_files:  
            log.warning(f"No audio files listed in bucket {settings.MINIO\_BUCKET\_AUDIO}")  
            return None

        random\_audio\_s3\_key \= random.choice(audio\_files)  
        local\_audio\_path \= os.path.join(temp\_dir\_for\_audio, os.path.basename(random\_audio\_s3\_key))  
          
        log.info(f"Downloading random audio track: {random\_audio\_s3\_key} to {local\_audio\_path}")  
        s3\_client.download\_file(settings.MINIO\_BUCKET\_AUDIO, random\_audio\_s3\_key, local\_audio\_path)  
        return local\_audio\_path  
    except ClientError as e:  
        log.error(f"S3 error listing/downloading audio from {settings.MINIO\_BUCKET\_AUDIO}: {e}")  
        return None  
    except Exception as e:  
        log.error(f"Unexpected error getting random audio track: {e}")  
        return None

@celery\_app.task(name="tasks.mix\_audio\_and\_transcode", bind=True, max\_retries=2, default\_retry\_delay=300)  
async def mix\_audio\_task(self, video\_id: int, local\_raw\_file\_path: str, temp\_dir: str):  
    log.info(f"Starting audio mix and transcode for video\_id: {video\_id}, path: {local\_raw\_file\_path}")

    \# Create a sub-temp directory for audio track to manage cleanup  
    audio\_temp\_dir \= tempfile.mkdtemp(prefix="voulezvous\_audio\_")  
    local\_audio\_track\_path \= await get\_random\_audio\_track\_path(audio\_temp\_dir)

    if not local\_audio\_track\_path:  
        log.warning(f"No audio track found for video\_id {video\_id}. Proceeding without audio mix.")  
        \# Potentially skip mixing and go straight to transcoding if allowed, or fail  
        \# For now, we'll assume audio mixing is required, so this would be an error path.  
        \# However, the prompt implies choosing \*a\* tribal track. If none, it's an issue.  
        \# For resilience, let's allow transcoding without mix if no audio available.  
        \# Fallback: call transcode with only video path.  
        pass \# \`local\_audio\_track\_path\` will be None

    output\_basename \= os.path.splitext(os.path.basename(local\_raw\_file\_path))\[0\]  
      
    transcode\_payload \= {  
        "input\_video\_path": local\_raw\_file\_path,  
        "output\_basename": output\_basename, \# Transcoder will append \_1080p.mp4 etc.  
        "temp\_dir\_for\_outputs": temp\_dir, \# Transcoder service will write outputs here  
    }  
    if local\_audio\_track\_path:  
        transcode\_payload\["input\_audio\_path"\] \= local\_audio\_track\_path

    async with get\_sync\_db\_context() as db:  
        video \= db.query(Video).filter(Video.id \== video\_id).first()  
        if not video: \# Should not happen if previous steps completed  
            log.error(f"Video {video\_id} not found before calling transcoder.")  
            \# Cleanup  
            if os.path.exists(local\_raw\_file\_path): os.remove(local\_raw\_file\_path)  
            if os.path.exists(temp\_dir): os.rmdir(temp\_dir)  
            if local\_audio\_track\_path and os.path.exists(local\_audio\_track\_path): os.remove(local\_audio\_track\_path)  
            if os.path.exists(audio\_temp\_dir): os.rmdir(audio\_temp\_dir)  
            return {"status": "error", "message": "Video not found"}  
        video.status \= VideoStatus.TRANSCODING  
        db.commit()

    try:  
        async with httpx.AsyncClient(timeout=None) as client: \# Long timeout for transcoding  
            log.info(f"Calling transcoder service: {settings.TRANSCODER\_URL}/transcode with payload: {transcode\_payload}")  
            response \= await client.post(f"{settings.TRANSCODER\_URL}/transcode", json=transcode\_payload)  
            response.raise\_for\_status() \# Raise HTTPError for bad responses (4xx or 5xx)  
              
            transcode\_result \= response.json()  
            log.info(f"Transcoder service response: {transcode\_result}")

            if transcode\_result.get("status") \== "success":  
                output\_paths \= transcode\_result.get("output\_paths", {})  
                path\_1080p \= output\_paths.get("1080p")  
                path\_720p \= output\_paths.get("720p")

                if not path\_720p: \# 720p is mandatory  
                    raise ValueError("Transcoder did not return a 720p output path.")

                \# Proceed to publish task  
                from .publish import publish\_video\_task \# Import here  
                publish\_video\_task.delay(  
                    video\_id=video\_id,  
                    local\_path\_1080p=path\_1080p, \# Can be None  
                    local\_path\_720p=path\_720p,  
                    original\_raw\_path=local\_raw\_file\_path, \# For cleanup  
                    temp\_dir=temp\_dir \# For cleanup  
                )  
                \# Audio cleanup is done after this task, regardless of transcoder success/fail within this try block  
            else:  
                error\_msg \= transcode\_result.get("message", "Transcoding failed without specific message.")  
                raise ValueError(f"Transcoding reported failure: {error\_msg}")

    except httpx.HTTPStatusError as e:  
        error\_msg \= f"Transcoder service HTTP error for video\_id {video\_id}: {e.response.status\_code} \- {e.response.text}"  
        log.error(error\_msg)  
        \# Retry if applicable, or fail  
        \# self.retry(exc=e) \# if we want celery to retry the whole task  
    except Exception as e:  
        error\_msg \= f"Error during mix/transcode for video\_id {video\_id}: {e}"  
        log.error(error\_msg)  
      
    \# Common error handling for exceptions from this task (not transcoder internal errors if it returns 200 error)  
    if 'error\_msg' in locals() and error\_msg: \# If any exception occurred above  
        async with get\_sync\_db\_context() as db:  
            video \= db.query(Video).filter(Video.id \== video\_id).first()  
            if video:  
                video.status \= VideoStatus.FAILED  
                video.error\_message \= str(error\_msg)\[:250\]  
                db.commit()  
        \# Don't proceed to publish if this task itself failed.  
        \# Cleanup is important  
        if os.path.exists(local\_raw\_file\_path): os.remove(local\_raw\_file\_path)  
        \# Transcoder output paths might exist or not, temp\_dir should contain them  
        \# For simplicity, just remove the temp\_dir which should contain everything  
        if os.path.exists(temp\_dir):  
            try:  
                import shutil  
                shutil.rmtree(temp\_dir)  
                log.info(f"Cleaned up temp directory: {temp\_dir}")  
            except Exception as e\_clean:  
                log.error(f"Error cleaning up temp\_dir {temp\_dir}: {e\_clean}")  
        \# If self.retry is called, celery handles it. If not, this is the final state for this task.  
        return {"status": "error", "message": error\_msg} \# Ensure this is returned if error

    finally: \# Always clean up the downloaded audio track and its temp dir  
        if local\_audio\_track\_path and os.path.exists(local\_audio\_track\_path):  
            os.remove(local\_audio\_track\_path)  
        if os.path.exists(audio\_temp\_dir):  
            os.rmdir(audio\_temp\_dir)  
        log.info(f"Cleaned up audio temp resources for video\_id {video\_id}")

    return {"status": "success", "video\_id": video\_id, "message": "Transcoding submitted successfully, awaiting publish."}  
\`\`\`

\---  
\*\*\`voulezvous-tv/ingest-worker/tasks/publish.py\`\*\*  
\---  
\`\`\`python  
import os  
import boto3  
from botocore.client import Config  
from botocore.exceptions import ClientError  
import redis  
from datetime import datetime

from ingest\_worker.celery\_app import celery\_app  
from shared.settings import settings  
from shared.logger import log  
from shared.utils import get\_utc\_now, generate\_file\_hash  
from api\_gateway.models.video import Video, VideoStatus  
from api\_gateway.database import get\_sync\_db\_context

@celery\_app.task(name="tasks.publish\_video", bind=True, max\_retries=3, default\_retry\_delay=60)  
async def publish\_video\_task(self, video\_id: int, local\_path\_1080p: str | None, local\_path\_720p: str, original\_raw\_path: str, temp\_dir: str):  
    log.info(f"Starting publish for video\_id: {video\_id}. 720p: {local\_path\_720p}, 1080p: {local\_path\_1080p}")

    s3\_client \= boto3.client(  
        "s3",  
        endpoint\_url=f"{'https://' if settings.MINIO\_USE\_SSL else 'http://'}{settings.MINIO\_ENDPOINT}",  
        aws\_access\_key\_id=settings.MINIO\_ACCESS\_KEY,  
        aws\_secret\_access\_key=settings.MINIO\_SECRET\_KEY,  
        config=Config(signature\_version="s3v4"),  
        region\_name="us-east-1",  
    )  
      
    redis\_client \= redis.Redis.from\_url(settings.REDIS\_URL, decode\_responses=True)

    s3\_key\_720p \= None  
    s3\_key\_1080p \= None

    try:  
        async with get\_sync\_db\_context() as db:  
            video \= db.query(Video).filter(Video.id \== video\_id).first()  
            if not video:  
                log.error(f"Video ID {video\_id} not found in DB during publish task.")  
                \# Cleanup handled in finally  
                return {"status": "error", "message": "Video not found"}  
              
            video.status \= VideoStatus.PUBLISHING \# Mark as publishing  
            db.commit()

            base\_s3\_key\_name \= f"{video.id}\_{os.path.splitext(video.original\_filename)\[0\]}"

            \# Upload 720p (mandatory)  
            s3\_key\_720p \= f"videos/{base\_s3\_key\_name}\_720p.mp4"  
            log.info(f"Uploading {local\_path\_720p} to S3 bucket {settings.MINIO\_BUCKET\_READY} as {s3\_key\_720p}")  
            s3\_client.upload\_file(local\_path\_720p, settings.MINIO\_BUCKET\_READY, s3\_key\_720p)  
            video.s3\_key\_720p \= s3\_key\_720p  
            log.info(f"Successfully uploaded {s3\_key\_720p}")

            \# Upload 1080p (optional)  
            if local\_path\_1080p and os.path.exists(local\_path\_1080p):  
                s3\_key\_1080p \= f"videos/{base\_s3\_key\_name}\_1080p.mp4"  
                log.info(f"Uploading {local\_path\_1080p} to S3 bucket {settings.MINIO\_BUCKET\_READY} as {s3\_key\_1080p}")  
                s3\_client.upload\_file(local\_path\_1080p, settings.MINIO\_BUCKET\_READY, s3\_key\_1080p)  
                video.s3\_key\_1080p \= s3\_key\_1080p  
                log.info(f"Successfully uploaded {s3\_key\_1080p}")

            \# Generate hash of the original raw file if not already done (it might be done earlier)  
            if not video.file\_hash\_raw and os.path.exists(original\_raw\_path):  
                try:  
                    video.file\_hash\_raw \= generate\_file\_hash(original\_raw\_path)  
                except Exception as e\_hash:  
                    log.warning(f"Could not generate hash for {original\_raw\_path}: {e\_hash}")  
              
            video.status \= VideoStatus.READY  
            video.processed\_at \= get\_utc\_now()  
            db.commit()  
            db.refresh(video) \# Get updated data like processed\_at

        \# Update Redis set of ready videos  
        redis\_client.sadd("voulezvous:ready\_video\_ids", str(video\_id))  
        log.info(f"Video ID {video\_id} added to Redis 'voulezvous:ready\_video\_ids' set.")

        log.info(f"Publish successful for video\_id {video\_id}. S3 Keys: 720p={s3\_key\_720p}, 1080p={s3\_key\_1080p}")  
        return {  
            "status": "success",   
            "video\_id": video\_id,   
            "s3\_key\_720p": s3\_key\_720p,   
            "s3\_key\_1080p": s3\_key\_1080p  
        }

    except ClientError as e:  
        error\_msg \= f"S3 upload error during publish for video\_id {video\_id}: {e}"  
        log.error(error\_msg)  
    except redis.RedisError as e:  
        error\_msg \= f"Redis error during publish for video\_id {video\_id}: {e}"  
        log.error(error\_msg) \# This is problematic, DB is updated but Redis isn't  
    except Exception as e:  
        error\_msg \= f"Unexpected error publishing video\_id {video\_id}: {e}"  
        log.error(error\_msg)

    \# Common error handling for exceptions  
    if 'error\_msg' in locals() and error\_msg:  
        async with get\_sync\_db\_context() as db:  
            video \= db.query(Video).filter(Video.id \== video\_id).first()  
            if video: \# If an error occurred after initial status update  
                video.status \= VideoStatus.FAILED  
                video.error\_message \= str(error\_msg)\[:250\]  
                db.commit()  
        try:  
            self.retry(exc=Exception(error\_msg)) \# Retry with original exception if possible  
        except Exception as retry\_exc: \# If retry fails or max retries exceeded  
            log.error(f"Max retries exceeded or retry failed for publish task {video\_id}: {retry\_exc}")  
            return {"status": "error", "message": error\_msg} \# Final error state

    finally:  
        \# Clean up all local files from the temp\_dir  
        if os.path.exists(temp\_dir):  
            try:  
                import shutil  
                shutil.rmtree(temp\_dir)  
                log.info(f"Cleaned up temp directory: {temp\_dir}")  
            except Exception as e\_clean:  
                log.error(f"Error cleaning up temp\_dir {temp\_dir}: {e\_clean}")  
        \# original\_raw\_path might be outside temp\_dir if it was handled differently by download  
        \# but the current design puts it inside temp\_dir. If it's separate, clean it too.  
        \# if os.path.exists(original\_raw\_path) and not original\_raw\_path.startswith(temp\_dir):  
        \#    os.remove(original\_raw\_path)

\`\`\`

\---  
\*\*\`voulezvous-tv/ingest-worker/Dockerfile\`\*\*  
\---  
\`\`\`dockerfile  
FROM python:3.11-slim

WORKDIR /app

\# Install system dependencies  
RUN apt-get update && \\  
    apt-get install \-y \--no-install-recommends \\  
    ffmpeg \\  
    \# Add any other system dependencies needed by ffprobe/ffmpeg or other tools  
    && apt-get clean && \\  
    rm \-rf /var/lib/apt/lists/\*

COPY ./requirements.txt /app/requirements.txt  
RUN pip install \--no-cache-dir \-r requirements.txt

\# Copy shared library first (if it changes, this layer rebuilds)  
COPY ./shared /app/shared  
COPY ./api\_gateway/models /app/api\_gateway/models \# For SQLAlchemy models if used by worker

COPY ./ingest-worker /app/ingest-worker

ENV PYTHONPATH /app

\# This will be the command to run Celery worker  
\# Example: celery \-A ingest\_worker.celery\_app worker \-l info \-P gevent \-c 10  
\# The actual command will be in docker-compose.yml or Kubernetes manifest  
CMD \["celery", "-A", "ingest\_worker.celery\_app", "worker", "-l", "INFO", "-P", "solo"\]  
\# For production, consider using \-P gevent or \-P eventlet with more concurrency:  
\# CMD \["celery", "-A", "ingest\_worker.celery\_app", "worker", "-l", "INFO", "-P", "gevent", "-c", "4"\]  
\`\`\`

\---  
\*\*\`voulezvous-tv/transcoder/transcode.py\`\*\* (This is the FastAPI app for the transcoder service)  
\---  
\`\`\`python  
import os  
import subprocess  
import tempfile  
from fastapi import FastAPI, HTTPException, BackgroundTasks  
from pydantic import BaseModel  
import shutil

from shared.logger import log \# Assuming shared logger is available  
from shared.settings import settings \# Assuming shared settings is available for paths etc.

app \= FastAPI(title="VoulezVous Transcoder Service")

class TranscodeRequest(BaseModel):  
    input\_video\_path: str  
    output\_basename: str \# e.g., "myvideo" \-\> myvideo\_1080p.mp4, myvideo\_720p.mp4  
    temp\_dir\_for\_outputs: str \# Directory where transcoded files should be placed by this service  
    input\_audio\_path: str | None \= None \# Optional path to tribal audio track

class TranscodeResponse(BaseModel):  
    status: str  
    message: str  
    output\_paths: dict \= {} \# e.g. {"1080p": "/path/to/1080p.mp4", "720p": "/path/to/720p.mp4"}

def run\_ffmpeg\_command(cmd\_list: list\[str\]):  
    log.info(f"Executing FFmpeg command: {' '.join(cmd\_list)}")  
    try:  
        process \= subprocess.run(cmd\_list, capture\_output=True, text=True, check=True)  
        log.info(f"FFmpeg stdout: {process.stdout}")  
        log.info(f"FFmpeg stderr: {process.stderr}") \# FFmpeg often logs progress to stderr  
        return True  
    except subprocess.CalledProcessError as e:  
        log.error(f"FFmpeg command failed. Return code: {e.returncode}")  
        log.error(f"FFmpeg stdout: {e.stdout}")  
        log.error(f"FFmpeg stderr: {e.stderr}")  
        raise \# Re-raise to be caught by the endpoint  
    except Exception as e:  
        log.error(f"Unexpected error running FFmpeg: {e}")  
        raise

@app.post("/transcode", response\_model=TranscodeResponse)  
async def transcode\_video\_endpoint(request: TranscodeRequest):  
    log.info(f"Received transcode request: {request.model\_dump\_json(indent=2)}")

    if not os.path.exists(request.input\_video\_path):  
        log.error(f"Input video path does not exist: {request.input\_video\_path}")  
        raise HTTPException(status\_code=404, detail="Input video path not found.")  
      
    if request.input\_audio\_path and not os.path.exists(request.input\_audio\_path):  
        log.error(f"Input audio path does not exist: {request.input\_audio\_path}")  
        raise HTTPException(status\_code=404, detail="Input audio path not found.")

    if not os.path.isdir(request.temp\_dir\_for\_outputs):  
        log.error(f"Output temporary directory does not exist or is not a directory: {request.temp\_dir\_for\_outputs}")  
        \# Or try to create it: os.makedirs(request.temp\_dir\_for\_outputs, exist\_ok=True)  
        raise HTTPException(status\_code=400, detail="Output temporary directory is invalid.")

    output\_paths \= {}

    try:  
        \# \--- Loudnorm pre-pass and main transcode logic \---  
        \# This can get complex. We'll do a simplified version.  
        \# For true Loudnorm, it's often a two-pass process for integrated loudness.  
        \# Here, we'll simplify to a filtergraph for mixing and basic normalization.

        base\_ffmpeg\_cmd \= \["ffmpeg", "-y"\] \# \-y overwrites output files

        \# Input video  
        base\_ffmpeg\_cmd.extend(\["-i", request.input\_video\_path\])  
          
        audio\_filter\_complex\_parts \= \[\]  
        audio\_map\_output \= "\[a\_out\]" \# Default if no audio mixing

        if request.input\_audio\_path:  
            base\_ffmpeg\_cmd.extend(\["-i", request.input\_audio\_path\]) \# Add second input for audio  
            \# Mix video's original audio (if any) with the new audio track at 50/50  
            \# This assumes video is input 0, external audio is input 1  
            \# \[0:a\] refers to audio from first input, \[1:a\] to audio from second input  
            \# We need to handle cases where original video might not have audio.  
            \# A more robust way is to probe first, but for simplicity:  
            \# If original has audio: "\[0:a\]\[1:a\]amix=inputs=2:duration=longest:dropout\_transition=0,volume=1.0\[a\_mixed\]"  
            \# If original has no audio, just use external: "\[1:a\]volume=1.0\[a\_mixed\]"  
            \# For simplicity, we'll assume we always want to mix or replace.  
            \# This example mixes them:  
            audio\_filter\_complex\_parts.append("\[0:a?\]\[1:a\]amerge=inputs=2\[a\_merged\]; \[a\_merged\]pan=stereo|c0\<c0+c2|c1\<c1+c3\[a\_mixed\]")  
            \# Simpler mix (might be better for basic tribal overlay):  
            \# audio\_filter\_complex\_parts.append("\[0:a?\]\[1:a\]amix=inputs=2:duration=first:dropout\_transition=0,loudnorm\[a\_mixed\]")  
            \# If just replacing audio (ignoring original video's audio):  
            \# audio\_filter\_complex\_parts.append("\[1:a\]loudnorm\[a\_mixed\]") \# Use this if replacing  
            \# For 50/50 mix, and then loudnorm:  
            audio\_filter\_complex\_parts.append(  
                "\[0:a\]aformat=sample\_fmts=fltp:sample\_rates=48000:channel\_layouts=stereo\[va\];" \# Ensure video audio is stereo  
                "\[1:a\]aformat=sample\_fmts=fltp:sample\_rates=48000:channel\_layouts=stereo\[ea\];" \# Ensure external audio is stereo  
                "\[va\]\[ea\]amix=inputs=2:duration=longest:dropout\_transition=2,loudnorm=I=-16:LRA=11:TP=-1.5\[a\_out\]"  
            )  
            audio\_map\_output \= "\[a\_out\]"  
        else: \# No external audio, just apply loudnorm to original if it exists  
            audio\_filter\_complex\_parts.append("\[0:a?\]loudnorm=I=-16:LRA=11:TP=-1.5\[a\_out\]")  
            audio\_map\_output \= "\[a\_out\]"

        \# \--- Transcode to 1080p \---  
        output\_1080p \= os.path.join(request.temp\_dir\_for\_outputs, f"{request.output\_basename}\_1080p.mp4")  
        cmd\_1080p \= list(base\_ffmpeg\_cmd) \# Create a copy  
          
        filter\_complex\_1080p \= \[\]  
        filter\_complex\_1080p.extend(audio\_filter\_complex\_parts) \# Add audio processing  
        \# Video scaling for 1080p (vf stands for video filter)  
        \# We scale only if necessary or to ensure it's 1080p  
        filter\_complex\_1080p.append("\[0:v\]scale=-1:1080,format=yuv420p\[v\_out\]")

        cmd\_1080p.extend(\["-filter\_complex", ";".join(filter\_complex\_1080p)\])  
        cmd\_1080p.extend(\[  
            "-map", "\[v\_out\]",      \# Map processed video stream  
            "-map", audio\_map\_output, \# Map processed audio stream  
            "-c:v", "libx264", "-preset", "medium", "-crf", "22",  
            "-c:a", "aac", "-b:a", "192k",  
            "-movflags", "+faststart",  
            output\_1080p  
        \])  
        try:  
            run\_ffmpeg\_command(cmd\_1080p)  
            output\_paths\["1080p"\] \= output\_1080p  
        except Exception as e:  
            log.warning(f"Failed to transcode to 1080p: {e}. This might be optional.")  
            \# Continue to 720p, 1080p is not strictly mandatory by problem spec, 720p is.

        \# \--- Transcode to 720p \---  
        output\_720p \= os.path.join(request.temp\_dir\_for\_outputs, f"{request.output\_basename}\_720p.mp4")  
        cmd\_720p \= list(base\_ffmpeg\_cmd) \# Create a copy

        filter\_complex\_720p \= \[\]  
        filter\_complex\_720p.extend(audio\_filter\_complex\_parts) \# Add audio processing  
        filter\_complex\_720p.append("\[0:v\]scale=-1:720,format=yuv420p\[v\_out\]")

        cmd\_720p.extend(\["-filter\_complex", ";".join(filter\_complex\_720p)\])  
        cmd\_720p.extend(\[  
            "-map", "\[v\_out\]",  
            "-map", audio\_map\_output,  
            "-c:v", "libx264", "-preset", "medium", "-crf", "23",  
            "-c:a", "aac", "-b:a", "128k",  
            "-movflags", "+faststart",  
            output\_720p  
        \])  
        run\_ffmpeg\_command(cmd\_720p) \# This one is mandatory  
        output\_paths\["720p"\] \= output\_720p

        if not output\_paths.get("720p"):  
            raise ValueError("720p transcoding failed or did not produce an output.")

        log.info(f"Transcoding successful. Outputs: {output\_paths}")  
        return TranscodeResponse(status="success", message="Transcoding completed", output\_paths=output\_paths)

    except subprocess.CalledProcessError as e:  
        \# Error already logged by run\_ffmpeg\_command  
        \# Clean up any partially created files if necessary  
        for path in output\_paths.values(): \# remove successfully created ones if overall fails  
            if path and os.path.exists(path): os.remove(path)  
        raise HTTPException(status\_code=500, detail=f"FFmpeg execution failed: {e.stderr}")  
    except ValueError as e: \# For our internal checks like missing 720p  
        log.error(f"Transcoding validation error: {e}")  
        for path in output\_paths.values():  
            if path and os.path.exists(path): os.remove(path)  
        raise HTTPException(status\_code=500, detail=str(e))  
    except Exception as e:  
        log.error(f"Unexpected error during transcoding: {e}")  
        for path in output\_paths.values():  
            if path and os.path.exists(path): os.remove(path)  
        raise HTTPException(status\_code=500, detail=f"Unexpected error: {str(e)}")

@app.get("/health")  
async def health\_check():  
    return {"status": "ok", "service": "Transcoder"}

\# If running this file directly (for local dev)  
if \_\_name\_\_ \== "\_\_main\_\_":  
    import uvicorn  
    \# This requires shared.settings and shared.logger to be accessible  
    \# For direct run, you might need to adjust PYTHONPATH or temporarily copy shared  
    \# Or, it's better run via docker-compose where paths are set up.  
    \# Create dummy shared for direct run if needed:  
    \# if not os.path.exists("shared"):  
    \#    os.makedirs("shared")  
    \#    with open("shared/logger.py", "w") as f: f.write("class Logger:\\n  def info(self, msg): print(f'INFO: {msg}')\\n  def error(self, msg): print(f'ERROR: {msg}')\\nlog=Logger()")  
    \#    with open("shared/settings.py", "w") as f: f.write("class S:\\n  TRANSCODER\_PORT=8002\\nsettings=S()")

    uvicorn.run(app, host="0.0.0.0", port=settings.TRANSCODER\_PORT)  
\`\`\`

\---  
\*\*\`voulezvous-tv/transcoder/Dockerfile\`\*\*  
\---  
\`\`\`dockerfile  
FROM python:3.11-slim

WORKDIR /app

\# Install system dependencies  
RUN apt-get update && \\  
    apt-get install \-y \--no-install-recommends \\  
    ffmpeg \\  
    && apt-get clean && \\  
    rm \-rf /var/lib/apt/lists/\*

COPY ./requirements.txt /app/requirements.txt  
RUN pip install \--no-cache-dir \-r requirements.txt

\# Copy shared library  
COPY ./shared /app/shared

COPY ./transcoder/transcode.py /app/transcode.py

ENV PYTHONPATH /app  
ENV PYTHONUNBUFFERED 1 \# Ensures logs are sent straight to stdout/stderr

EXPOSE 8002

CMD \["uvicorn", "transcode:app", "--host", "0.0.0.0", "--port", "8002"\]  
\`\`\`

\---  
\*\*\`voulezvous-tv/scheduler-beat/beat.py\`\*\*  
\---  
\`\`\`python  
from celery import Celery  
from celery.schedules import crontab  
import redis  
from sqlalchemy import create\_engine, text, func, and\_  
from sqlalchemy.orm import sessionmaker  
from datetime import datetime, timedelta

from shared.settings import settings  
from shared.logger import log  
from api\_gateway.models.video import Video, VideoStatus, PlayHistory \# Assuming models are accessible

\# Celery app for beat (can be the same as worker or separate)  
\# Using the same app definition as worker for simplicity here  
\# If beat is a very light process, it can share the worker's app instance.  
\# For true separation, define a new Celery app instance just for beat.  
from ingest\_worker.celery\_app import celery\_app as beat\_app \# Re-use for config

\# Database setup (sync for beat)  
engine \= create\_engine(settings.SYNC\_DATABASE\_URL)  
SessionLocal \= sessionmaker(autocommit=False, autoflush=False, bind=engine)

\# Redis client  
redis\_client \= redis.Redis.from\_url(settings.REDIS\_URL, decode\_responses=True)

NEXT\_VIDEO\_REDIS\_KEY \= "voulezvous:next\_video\_id"  
PLAYED\_TODAY\_REDIS\_SET\_KEY\_PREFIX \= "voulezvous:played\_today:" \# Suffix with YYYY-MM-DD

@beat\_app.on\_after\_finalize.connect  
def setup\_periodic\_tasks(sender, \*\*kwargs):  
    \# Runs the scheduler task every minute  
    sender.add\_periodic\_task(  
        60.0,  \# Run every 60 seconds  
        schedule\_next\_video.s(),  
        name="schedule-next-video-every-minute",  
    )  
    \# Task to clear out old PlayHistory records from DB periodically (e.g., daily)  
    sender.add\_periodic\_task(  
        crontab(hour=0, minute=5), \# Run daily at 00:05 UTC  
        clear\_old\_play\_history.s(),  
        name="clear-old-play-history"  
    )  
    \# Task to clear Redis "played today" sets (also daily, slightly after DB clear)  
    sender.add\_periodic\_task(  
        crontab(hour=0, minute=10), \# Run daily at 00:10 UTC  
        clear\_redis\_played\_today\_sets.s(),  
        name="clear-redis-played-today-sets"  
    )

@beat\_app.task(name="tasks.schedule\_next\_video")  
def schedule\_next\_video():  
    log.info("Scheduler beat: Running schedule\_next\_video task.")  
    db \= SessionLocal()  
    try:  
        \# Check if a video is already scheduled and not yet "played" (conceptually)  
        \# For simplicity, if NEXT\_VIDEO\_REDIS\_KEY exists, we assume it's good enough for now.  
        \# A more robust check might involve checking its play timestamp.  
        current\_next\_video\_id \= redis\_client.get(NEXT\_VIDEO\_REDIS\_KEY)  
        if current\_next\_video\_id:  
            \# Optionally: verify this video is still valid and ready in DB  
            video\_check \= db.query(Video).filter(Video.id \== int(current\_next\_video\_id), Video.status \== VideoStatus.READY).first()  
            if video\_check:  
                log.info(f"Scheduler beat: Video ID {current\_next\_video\_id} is already scheduled. Skipping.")  
                return  
            else:  
                log.warning(f"Scheduler beat: Scheduled video ID {current\_next\_video\_id} no longer valid/ready. Clearing and rescheduling.")  
                redis\_client.delete(NEXT\_VIDEO\_REDIS\_KEY)

        \# Get videos played in the last X hours (from PlayHistory table)  
        \# Or, use a Redis set for "played today" for faster lookups  
        \# For this example, using PlayHistory DB table for "don't repeat in X hours"  
        cutoff\_time \= datetime.utcnow() \- timedelta(hours=settings.SCHEDULER\_REPEAT\_WINDOW\_HOURS)  
          
        recently\_played\_video\_ids\_query \= db.query(PlayHistory.video\_id).filter(PlayHistory.played\_at \>= cutoff\_time)  
        recently\_played\_video\_ids \= {row\[0\] for row in recently\_played\_video\_ids\_query.all()}  
          
        log.info(f"Scheduler beat: Recently played video IDs (last {settings.SCHEDULER\_REPEAT\_WINDOW\_HOURS}h): {recently\_played\_video\_ids}")

        \# Find a 'READY' video that hasn't been played recently, prioritizing those never played or played longest ago  
        next\_video\_to\_play \= db.query(Video)\\  
            .filter(Video.status \== VideoStatus.READY)\\  
            .filter(Video.id.notin\_(recently\_played\_video\_ids))\\  
            .order\_by(Video.last\_played\_at.asc().nullsfirst(), func.random())\\  
            .first() \# func.random() for some variety among least recently played

        if next\_video\_to\_play:  
            redis\_client.set(NEXT\_VIDEO\_REDIS\_KEY, str(next\_video\_to\_play.id))  
            log.info(f"Scheduler beat: Scheduled video ID {next\_video\_to\_play.id} as next. Title: {next\_video\_to\_play.original\_filename}")  
            \# The \`last\_played\_at\` for the video and PlayHistory entry creation  
            \# will be updated by the /videos/next endpoint when it's actually served.  
        else:  
            \# Fallback: if no unplayed videos, pick one of the 'READY' videos at random,  
            \# even if played recently (better than showing nothing, or clear fallback logic).  
            \# This might happen if all videos were played within SCHEDULER\_REPEAT\_WINDOW\_HOURS.  
            log.warning("Scheduler beat: No ideal video found (all ready videos played recently). Trying to pick any READY video.")  
            any\_ready\_video \= db.query(Video)\\  
                .filter(Video.status \== VideoStatus.READY)\\  
                .order\_by(Video.last\_played\_at.asc().nullsfirst(), func.random())\\  
                .first()  
            if any\_ready\_video:  
                redis\_client.set(NEXT\_VIDEO\_REDIS\_KEY, str(any\_ready\_video.id))  
                log.info(f"Scheduler beat: Fallback \- Scheduled video ID {any\_ready\_video.id} (played recently). Title: {any\_ready\_video.original\_filename}")  
            else:  
                log.error("Scheduler beat: No READY videos found in the database at all\!")  
                \# Potentially set a special "fallback" key or clear the next\_video key  
                redis\_client.delete(NEXT\_VIDEO\_REDIS\_KEY) \# Ensure no stale ID

    except redis.RedisError as e:  
        log.error(f"Scheduler beat: Redis error: {e}")  
    except Exception as e:  
        log.error(f"Scheduler beat: Error in schedule\_next\_video: {e}", exc\_info=True)  
    finally:  
        db.close()

@beat\_app.task(name="tasks.clear\_old\_play\_history")  
def clear\_old\_play\_history():  
    \# Clear PlayHistory records older than, say, 7 days to keep the table size manageable  
    \# The SCHEDULER\_REPEAT\_WINDOW\_HOURS is for selection, this is for DB cleanup.  
    db \= SessionLocal()  
    try:  
        cutoff\_days \= 7   
        cutoff\_date \= datetime.utcnow() \- timedelta(days=cutoff\_days)  
        deleted\_count \= db.query(PlayHistory).filter(PlayHistory.played\_at \< cutoff\_date).delete(synchronize\_session=False)  
        db.commit()  
        log.info(f"Scheduler beat: Cleared {deleted\_count} PlayHistory records older than {cutoff\_days} days.")  
    except Exception as e:  
        log.error(f"Scheduler beat: Error clearing old PlayHistory: {e}", exc\_info=True)  
        db.rollback()  
    finally:  
        db.close()

@beat\_app.task(name="tasks.clear\_redis\_played\_today\_sets")  
def clear\_redis\_played\_today\_sets():  
    \# This task is if you were using daily Redis sets like "voulezvous:played\_today:YYYY-MM-DD"  
    \# For simplicity, the current scheduler uses the DB PlayHistory table with a time window.  
    \# If you switch to Redis sets for "played today", implement cleanup here.  
    log.info("Scheduler beat: (No-op) clear\_redis\_played\_today\_sets called. Implement if using daily Redis sets.")  
    \# Example if using date-suffixed keys:  
    \# yesterday \= (datetime.utcnow() \- timedelta(days=1)).strftime('%Y-%m-%d')  
    \# key\_to\_delete \= f"{PLAYED\_TODAY\_REDIS\_SET\_KEY\_PREFIX}{yesterday}"  
    \# if redis\_client.exists(key\_to\_delete):  
    \#     redis\_client.delete(key\_to\_delete)  
    \#     log.info(f"Scheduler beat: Deleted Redis key {key\_to\_delete}")

\# To run Celery Beat (this command should be in Dockerfile or K8s manifest)  
\# celery \-A scheduler\_beat.beat beat \-l info \--scheduler django\_celery\_beat.schedulers:DatabaseScheduler  
\# Note: If using DatabaseScheduler, you need django\_celery\_beat installed and configured.  
\# For a simpler setup without Django, the default scheduler stores schedule in a local shelve file.  
\# The @beat\_app.on\_after\_finalize.connect approach works with the default scheduler.  
\`\`\`

\---  
\*\*\`voulezvous-tv/scheduler-beat/Dockerfile\`\*\*  
\---  
\`\`\`dockerfile  
FROM python:3.11-slim

WORKDIR /app

\# Install any system dependencies if needed (e.g. for database client libraries if not pure python)  
\# RUN apt-get update && apt-get install \-y ... && rm \-rf /var/lib/apt/lists/\*

COPY ./requirements.txt /app/requirements.txt  
RUN pip install \--no-cache-dir \-r requirements.txt

\# Copy shared library first  
COPY ./shared /app/shared  
COPY ./api\_gateway/models /app/api\_gateway/models \# For SQLAlchemy models if used by beat  
COPY ./ingest\_worker/celery\_app.py /app/ingest\_worker/celery\_app.py \# If reusing app definition

COPY ./scheduler-beat/beat.py /app/scheduler\_beat/beat.py \# Main beat logic

ENV PYTHONPATH /app

\# Command to run Celery Beat.  
\# Ensure \`scheduler\_beat.beat\_app\` correctly points to your Celery app instance.  
\# The \--pidfile argument helps manage the beat process, especially if not using a process manager like supervisord.  
\# Remove \--pidfile if running in Docker where it's less necessary.  
CMD \["celery", "-A", "scheduler\_beat.beat\_app", "beat", "-l", "INFO", "--scheduler", "celery.beat.PersistentScheduler"\]  
\# PersistentScheduler uses a local shelve file to store schedule state.  
\`\`\`

\---  
\*\*\`voulezvous-tv/api-gateway/routers/\_\_init\_\_.py\`\*\* (Empty)  
\---

\---  
\*\*\`voulezvous-tv/api-gateway/routers/videos.py\`\*\*  
\---  
\`\`\`python  
import os  
import uuid  
import shutil  
import tempfile  
import boto3  
from botocore.client import Config  
from botocore.exceptions import ClientError  
from fastapi import APIRouter, HTTPException, UploadFile, File, Depends, Form, BackgroundTasks  
from sqlalchemy.ext.asyncio import AsyncSession  
from sqlalchemy import select, func  
import redis.asyncio as aioredis \# Async Redis client

from shared.settings import settings  
from shared.logger import log  
from shared.utils import verify\_token, get\_utc\_now, slugify  
from api\_gateway.database import get\_db  
from api\_gateway.models.video import Video, VideoStatus, PlayHistory  
from ingest\_worker.celery\_app import celery\_app \# Import celery app to send tasks

router \= APIRouter(prefix="/videos", tags=\["videos"\])

\# Initialize async Redis client globally or per request (global is fine here)  
async def get\_redis\_client():  
    return aioredis.from\_url(settings.REDIS\_URL, decode\_responses=True)

@router.post("/upload", status\_code=202, dependencies=\[Depends(verify\_token)\])  
async def upload\_video(  
    background\_tasks: BackgroundTasks,  
    file: UploadFile \= File(...),  
    title: str | None \= Form(None), \# Optional title from form data  
    db: AsyncSession \= Depends(get\_db)  
):  
    log.info(f"Upload request received for file: {file.filename}")  
    if not file.filename:  
        raise HTTPException(status\_code=400, detail="No filename provided.")

    \# Sanitize filename for S3 key and local saving  
    original\_filename\_slug \= slugify(os.path.splitext(file.filename)\[0\])  
    file\_extension \= os.path.splitext(file.filename)\[1\].lower()  
    if file\_extension not in \[".mp4", ".mov", ".mkv", ".avi", ".webm"\]: \# Basic check  
        raise HTTPException(status\_code=400, detail=f"Unsupported file type: {file\_extension}")

    \# Create a unique S3 key for the raw file  
    s3\_key\_raw \= f"uploads/{uuid.uuid4()}\_{original\_filename\_slug}{file\_extension}"  
      
    temp\_dir \= tempfile.mkdtemp(prefix="voulezvous\_upload\_")  
    temp\_file\_path \= os.path.join(temp\_dir, file.filename) \# Use original filename in temp dir

    try:  
        \# Save uploaded file temporarily to disk  
        with open(temp\_file\_path, "wb") as buffer:  
            shutil.copyfileobj(file.file, buffer)  
        log.info(f"File temporarily saved to: {temp\_file\_path}")

        \# Upload to MinIO raw bucket  
        s3\_client \= boto3.client(  
            "s3",  
            endpoint\_url=f"{'https://' if settings.MINIO\_USE\_SSL else 'http://'}{settings.MINIO\_ENDPOINT}",  
            aws\_access\_key\_id=settings.MINIO\_ACCESS\_KEY,  
            aws\_secret\_access\_key=settings.MINIO\_SECRET\_KEY,  
            config=Config(signature\_version="s3v4"),  
            region\_name="us-east-1"  
        )  
        s3\_client.upload\_file(temp\_file\_path, settings.MINIO\_BUCKET\_RAW, s3\_key\_raw)  
        log.info(f"File uploaded to MinIO raw bucket: {settings.MINIO\_BUCKET\_RAW}/{s3\_key\_raw}")

        \# Create video record in PostgreSQL  
        db\_video \= Video(  
            original\_filename=title if title else file.filename,  
            s3\_key\_raw=s3\_key\_raw,  
            status=VideoStatus.PENDING, \# Initial status  
            uploaded\_at=get\_utc\_now()  
        )  
        db.add(db\_video)  
        await db.commit()  
        await db.refresh(db\_video)  
        log.info(f"Video record created in DB with ID: {db\_video.id}")

        \# Send task to Celery ingest-worker (download from raw, then process)  
        \# The worker will download from s3\_key\_raw.  
        from ingest\_worker.tasks.download import download\_video\_task \# Import specific task  
        download\_video\_task.delay(video\_id=db\_video.id, s3\_key\_raw=s3\_key\_raw)  
        log.info(f"Celery task 'download\_video\_task' enqueued for video ID: {db\_video.id}")

        return {  
            "message": "File upload accepted, processing started.",  
            "video\_id": db\_video.id,  
            "filename": file.filename,  
            "s3\_raw\_key": s3\_key\_raw,  
        }

    except ClientError as e:  
        log.error(f"S3 upload failed for {file.filename}: {e}")  
        \# db.rollback() \# If DB commit failed, or handle partial failure  
        raise HTTPException(status\_code=500, detail="Could not upload file to S3.")  
    except Exception as e:  
        log.error(f"Error during video upload processing: {e}", exc\_info=True)  
        \# await db.rollback() \# Rollback DB changes if any error occurs  
        raise HTTPException(status\_code=500, detail=f"An unexpected error occurred: {str(e)}")  
    finally:  
        \# Clean up temp file in background to not block response  
        background\_tasks.add\_task(shutil.rmtree, temp\_dir)  
        if file and hasattr(file, 'file') and not file.file.closed:  
            file.file.close()

@router.get("/next")  
async def get\_next\_video(  
    db: AsyncSession \= Depends(get\_db),  
    redis: aioredis.Redis \= Depends(get\_redis\_client)  
):  
    next\_video\_id\_str \= await redis.get("voulezvous:next\_video\_id")  
      
    video\_data \= None  
    cdn\_base \= settings.CDN\_BASE\_URL.rstrip('/')  
      
    if next\_video\_id\_str:  
        try:  
            next\_video\_id \= int(next\_video\_id\_str)  
            log.info(f"Next video ID from Redis: {next\_video\_id}")  
              
            \# Fetch video details from DB  
            stmt \= select(Video).where(Video.id \== next\_video\_id, Video.status \== VideoStatus.READY)  
            result \= await db.execute(stmt)  
            video \= result.scalars().first()

            if video:  
                log.info(f"Serving video: {video.original\_filename} (ID: {video.id})")  
                s3\_key \= video.s3\_key\_720p \# Prioritize 720p, or add logic for 1080p if client requests/supports  
                if not s3\_key: \# Should not happen if status is READY and 720p is mandatory  
                     log.error(f"Video ID {video.id} is READY but has no s3\_key\_720p. This is an issue.")  
                     \# Fallback below will be triggered.  
                else:  
                    video\_url \= f"{cdn\_base}/{settings.MINIO\_BUCKET\_READY}/{s3\_key}"  
                    video\_data \= {  
                        "id": video.id,  
                        "title": video.original\_filename,  
                        "url\_720p": video\_url, \# Assuming 720p is default  
                        "url\_1080p": f"{cdn\_base}/{settings.MINIO\_BUCKET\_READY}/{video.s3\_key\_1080p}" if video.s3\_key\_1080p else None,  
                        "duration\_seconds": video.duration\_seconds,  
                    }  
                      
                    \# Update last\_played\_at and add to PlayHistory  
                    video.last\_played\_at \= get\_utc\_now()  
                    play\_record \= PlayHistory(video\_id=video.id, played\_at=video.last\_played\_at)  
                    db.add(video)  
                    db.add(play\_record)  
                    await db.commit()  
                    log.info(f"Updated last\_played\_at for video ID {video.id} and added to PlayHistory.")

                    \# Clear the 'next\_video\_id' from Redis so scheduler can pick a new one  
                    await redis.delete("voulezvous:next\_video\_id")  
                    log.info(f"Cleared 'voulezvous:next\_video\_id' from Redis.")

            else: \# Video ID from Redis not found or not ready in DB  
                log.warning(f"Video ID {next\_video\_id\_str} from Redis not found in DB or not READY. Serving fallback.")  
                await redis.delete("voulezvous:next\_video\_id") \# Clear stale ID

        except ValueError:  
            log.error(f"Invalid video ID in Redis: {next\_video\_id\_str}. Serving fallback.")  
            await redis.delete("voulezvous:next\_video\_id") \# Clear bad ID  
        except Exception as e:  
            log.error(f"Error processing next video ID {next\_video\_id\_str}: {e}. Serving fallback.", exc\_info=True)  
            \# Don't delete the key here, scheduler might re-evaluate. Or do, to force reschedule.  
            \# For safety, let's clear it if there was an issue fetching this specific one.  
            await redis.delete("voulezvous:next\_video\_id")

    if not video\_data: \# Fallback logic  
        log.info("Serving fallback video.")  
        \# Fallback video is assumed to be in MINIO\_BUCKET\_READY  
        fallback\_url \= f"{cdn\_base}/{settings.MINIO\_BUCKET\_READY}/{settings.FALLBACK\_VIDEO\_S3\_KEY}"  
        video\_data \= {  
            "id": 0, \# Special ID for fallback  
            "title": "VoulezVous.TV Fallback Loop",  
            "url\_720p": fallback\_url, \# Assuming fallback is one resolution  
            "url\_1080p": None,  
            "duration\_seconds": 10, \# Example duration  
            "is\_fallback": True  
        }

    return video\_data  
\`\`\`

\---  
\*\*\`voulezvous-tv/api-gateway/routers/buffer.py\`\*\*  
\---  
\`\`\`python  
from fastapi import APIRouter, HTTPException, Depends  
from sqlalchemy.ext.asyncio import AsyncSession  
from sqlalchemy import select, func  
import redis.asyncio as aioredis

from shared.settings import settings  
from shared.logger import log  
from api\_gateway.database import get\_db  
from api\_gateway.models.video import Video, VideoStatus

\# Placeholder for alerting functions  
async def send\_slack\_alert(message: str):  
    if settings.SLACK\_WEBHOOK\_URL:  
        \# Basic example, use httpx for async requests in production  
        try:  
            import httpx  
            async with httpx.AsyncClient() as client:  
                payload \= {"text": f":warning: VoulezVous.TV Alert: {message}"}  
                await client.post(settings.SLACK\_WEBHOOK\_URL, json=payload)  
            log.info(f"Sent Slack alert: {message}")  
        except Exception as e:  
            log.error(f"Failed to send Slack alert: {e}")  
    else:  
        log.warning(f"Slack alert not sent (no webhook URL): {message}")

async def send\_email\_alert(subject: str, body: str):  
    if settings.ALERT\_EMAIL\_TO and settings.SMTP\_HOST:  
        \# Basic example, use a proper email library like \`aiosmtplib\` for async  
        log.info(f"Email alert simulated: Subject='{subject}', Body='{body}'")  
        \# Implement actual email sending here  
    else:  
        log.warning(f"Email alert not sent (config missing): Subject='{subject}'")

router \= APIRouter(prefix="/buffer", tags=\["buffer\_status"\])

async def get\_redis\_client(): \# Copied from videos.py, consider moving to a shared deps.py  
    return aioredis.from\_url(settings.REDIS\_URL, decode\_responses=True)

@router.get("/status")  
async def get\_buffer\_status(  
    db: AsyncSession \= Depends(get\_db),  
    redis: aioredis.Redis \= Depends(get\_redis\_client) \# For checking 'ready\_video\_ids' size  
):  
    try:  
        \# Count of 'READY' videos in DB  
        stmt \= select(func.count(Video.id)).where(Video.status \== VideoStatus.READY)  
        result \= await db.execute(stmt)  
        ready\_videos\_count\_db \= result.scalar\_one\_or\_none() or 0

        \# Count of videos in Redis 'ready\_video\_ids' set (should ideally match DB)  
        ready\_videos\_count\_redis \= await redis.scard("voulezvous:ready\_video\_ids")

        \# Buffer level: simplistic percentage based on a target (e.g., 100 videos)  
        \# This is very basic; a real system might use hours of content.  
        target\_buffer\_size \= 100   
        buffer\_level\_percent \= (ready\_videos\_count\_db / target\_buffer\_size) \* 100 if target\_buffer\_size \> 0 else 0  
          
        \# Check if an alert needs to be triggered automatically (example threshold)  
        \# This could also be a Prometheus alert rule  
        BUFFER\_LOW\_THRESHOLD\_COUNT \= 10 \# Example: alert if fewer than 10 ready videos  
        if ready\_videos\_count\_db \< BUFFER\_LOW\_THRESHOLD\_COUNT:  
            alert\_message \= f"Buffer LOW\! Only {ready\_videos\_count\_db} videos ready (DB). Redis count: {ready\_videos\_count\_redis}."  
            log.warning(alert\_message)  
            \# Consider sending alerts only if not sent recently (rate limiting alerts)  
            \# await send\_slack\_alert(alert\_message)  
            \# await send\_email\_alert("VoulezVous.TV Buffer Low Alert", alert\_message)

        return {  
            "ready\_videos\_count\_db": ready\_videos\_count\_db,  
            "ready\_videos\_count\_redis": ready\_videos\_count\_redis,  
            "buffer\_level\_percentage": round(buffer\_level\_percent, 2),  
            "target\_buffer\_size\_videos": target\_buffer\_size,  
            "status\_message": "OK" if ready\_videos\_count\_db \>= BUFFER\_LOW\_THRESHOLD\_COUNT else "BUFFER\_LOW"  
        }  
    except Exception as e:  
        log.error(f"Error getting buffer status: {e}", exc\_info=True)  
        raise HTTPException(status\_code=500, detail="Failed to retrieve buffer status.")

@router.post("/alert/buffer")  
async def trigger\_manual\_buffer\_alert(message: str \= "Manual buffer alert triggered by operator."):  
    log.info(f"Manual buffer alert triggered: {message}")  
      
    \# You might want to add more context to the message automatically  
    full\_message \= f"MANUAL ALERT: {message}"

    await send\_slack\_alert(full\_message)  
    await send\_email\_alert("VoulezVous.TV Manual Alert", full\_message)  
      
    return {"status": "ok", "message": "Manual buffer alert sent."}

\`\`\`

\---  
\*\*\`voulezvous-tv/api-gateway/routers/command.py\`\*\*  
\---  
\`\`\`python  
from fastapi import APIRouter, HTTPException, Depends, Body  
from pydantic import BaseModel  
import httpx \# For making async HTTP requests to LLM

from shared.settings import settings  
from shared.logger import log  
from shared.utils import verify\_token

router \= APIRouter(prefix="/command", tags=\["command\_llm"\], dependencies=\[Depends(verify\_token)\])

class CommandRequest(BaseModel):  
    command\_text: str  
    context: dict | None \= None \# Optional context for the LLM

class CommandResponse(BaseModel):  
    status: str  
    original\_command: str  
    interpretation: str \# What the LLM thought the command meant  
    structured\_response: dict \# The LLM's structured output

@router.post("", response\_model=CommandResponse)  
async def process\_command(request: CommandRequest):  
    log.info(f"Received command: '{request.command\_text}' with context: {request.context}")

    \# This is a placeholder for actual LLM interaction.  
    \# You would format the prompt, send it to an LLM API (e.g., OpenAI, Ollama, a custom one),  
    \# and then parse the LLM's response into a structured format.

    \# Example prompt structure (very basic)  
    prompt \= f"""  
    You are an AI assistant for the VoulezVous.TV backend.  
    Interpret the following command and respond with a JSON object containing your interpretation and any relevant actions or data.  
    Command: "{request.command\_text}"  
    Context: {request.context if request.context else "No additional context provided."}  
      
    Example Desired JSON Output Structure:  
    {{  
      "interpretation": "User wants to X and Y.",  
      "action\_type": "SOME\_ACTION",  
      "parameters": {{ "param1": "value1" }}  
    }}  
      
    If the command is unclear, ask for clarification.  
    If the command is to query status, provide a placeholder for where that data would come from.  
      
    Respond ONLY with the JSON object.  
    """

    try:  
        async with httpx.AsyncClient(timeout=60.0) as client:  
            payload \= {  
                "model": settings.LLM\_MODEL\_NAME,  
                "prompt": prompt,  
                "format": "json", \# If LLM supports forcing JSON output  
                "stream": False  
            }  
            headers \= {}  
            if settings.LLM\_API\_KEY:  
                headers\["Authorization"\] \= f"Bearer {settings.LLM\_API\_KEY}"  
              
            log.info(f"Sending prompt to LLM: {settings.LLM\_API\_URL}")  
            response \= await client.post(settings.LLM\_API\_URL, json=payload, headers=headers)  
            response.raise\_for\_status() \# Raise HTTPError for bad responses (4xx or 5xx)  
              
            llm\_response\_json \= response.json()  
              
            \# Assuming the LLM returns a JSON string in a field like 'response' or 'generation'  
            \# This depends heavily on the specific LLM API. For Ollama, it might be in \`response.json()\['response'\]\`  
            \# and you might need \`json.loads(llm\_response\_json\['response'\])\`  
            \# For this example, let's assume the LLM API directly returns the structured JSON we asked for.  
            \# If it's a string field, like ollama:  
            \# import json  
            \# structured\_llm\_output \= json.loads(llm\_response\_json.get("response", "{}"))

            \# If the LLM API returns the JSON object directly at the root:  
            structured\_llm\_output \= llm\_response\_json 

            \# Basic validation of the LLM output  
            if not isinstance(structured\_llm\_output, dict) or \\  
               "interpretation" not in structured\_llm\_output or \\  
               not isinstance(structured\_llm\_output.get("interpretation"), str):  
                log.error(f"LLM response was not in the expected structured format: {structured\_llm\_output}")  
                \# Fallback or error response  
                return CommandResponse(  
                    status="error\_parsing\_llm",  
                    original\_command=request.command\_text,  
                    interpretation="LLM response format error.",  
                    structured\_response={"error": "Could not parse LLM output.", "raw\_output": structured\_llm\_output}  
                )

            log.info(f"LLM structured response: {structured\_llm\_output}")  
              
            \# Here, you might trigger actual backend actions based on \`structured\_llm\_output\`  
            \# For now, we just return it.

            return CommandResponse(  
                status="success",  
                original\_command=request.command\_text,  
                interpretation=structured\_llm\_output.get("interpretation", "N/A"),  
                structured\_response=structured\_llm\_output  
            )

    except httpx.HTTPStatusError as e:  
        error\_detail \= f"LLM API request failed: {e.response.status\_code} \- {e.response.text}"  
        log.error(error\_detail)  
        raise HTTPException(status\_code=502, detail=error\_detail) \# Bad Gateway if LLM service fails  
    except Exception as e:  
        error\_detail \= f"Error processing command with LLM: {str(e)}"  
        log.error(error\_detail, exc\_info=True)  
        raise HTTPException(status\_code=500, detail=error\_detail)

\`\`\`

\---  
\*\*\`voulezvous-tv/api-gateway/main.py\`\*\*  
\---  
\`\`\`python  
from fastapi import FastAPI, Request  
from fastapi.responses import JSONResponse  
from fastapi.middleware.cors import CORSMiddleware  
from contextlib import asynccontextmanager  
import time \# For X-Process-Time header

from shared.settings import settings  
from shared.logger import log  
from api\_gateway.routers import videos, buffer, command  
from api\_gateway.database import engine as async\_engine \# for checking connection  
from api\_gateway.models.video import Base as VideoBaseModel \# For creating tables

\# For Prometheus metrics  
from prometheus\_fastapi\_instrumentator import Instrumentator

\# Alembic: Ensure you run migrations to create tables.  
\# For quick dev startup, you can create tables here (not recommended for prod)  
\# async def create\_tables():  
\#     async with async\_engine.begin() as conn:  
\#         await conn.run\_sync(VideoBaseModel.metadata.create\_all)

@asynccontextmanager  
async def lifespan(app: FastAPI):  
    log.info("API Gateway starting up...")  
    \# await create\_tables() \# Uncomment if you want to auto-create tables on startup (dev only)  
    \# Add any startup logic here (e.g., connecting to DB, warming cache)  
    log.info(f"Database URL: {settings.DATABASE\_URL}")  
    log.info(f"Redis URL: {settings.REDIS\_URL}")  
    log.info(f"MinIO Endpoint: {settings.MINIO\_ENDPOINT}")  
    log.info("API Gateway startup complete.")  
    yield  
    \# Add any shutdown logic here  
    log.info("API Gateway shutting down...")

app \= FastAPI(  
    title="VoulezVous.TV API Gateway",  
    version="1.0.0",  
    lifespan=lifespan  
)

\# Prometheus Metrics  
Instrumentator().instrument(app).expose(app, include\_in\_schema=False, should\_gzip=True)

\# CORS Middleware  
\# Open for /videos/next and root, restricted for others.  
\# This is a bit tricky to do per-endpoint with middleware directly.  
\# A common pattern is to have different FastAPI apps or routers with different middleware,  
\# or handle CORS at the Ingress/API Gateway (e.g., NGINX, Traefik) level.  
\# For simplicity here, we'll allow specific origins.  
app.add\_middleware(  
    CORSMiddleware,  
    allow\_origins=\["\*"\], \# Be more specific in production, e.g., \["https://voulezvous.tv", "http://localhost:3000"\]  
    allow\_credentials=True,  
    allow\_methods=\["GET", "POST", "OPTIONS"\], \# OPTIONS is needed for preflight requests  
    allow\_headers=\["\*"\],  
    \# expose\_headers=\["X-Process-Time"\] \# If you add custom headers  
)  
\# If you need more granular CORS, you might need to apply it per-router or manually handle OPTIONS.

\# Middleware to add X-Process-Time header  
@app.middleware("http")  
async def add\_process\_time\_header(request: Request, call\_next):  
    start\_time \= time.time()  
    response \= await call\_next(request)  
    process\_time \= time.time() \- start\_time  
    response.headers\["X-Process-Time"\] \= str(process\_time)  
    return response

\# Basic Health Check  
@app.get("/", tags=\["health"\])  
async def health\_check():  
    \# Could add checks for DB, Redis connectivity here  
    return {"status": "ok", "service": "API Gateway", "version": app.version}

\# Include routers  
app.include\_router(videos.router)  
app.include\_router(buffer.router)  
app.include\_router(command.router)

\# Global exception handler (optional, FastAPI handles HTTPErrors well)  
@app.exception\_handler(Exception)  
async def global\_exception\_handler(request: Request, exc: Exception):  
    log.error(f"Unhandled exception for request {request.url}: {exc}", exc\_info=True)  
    return JSONResponse(  
        status\_code=500,  
        content={"message": "An internal server error occurred.", "detail": str(exc)},  
    )

\# If running this file directly (for local dev using uvicorn)  
if \_\_name\_\_ \== "\_\_main\_\_":  
    import uvicorn  
    log.info(f"Starting API Gateway on {settings.API\_GATEWAY\_HOST}:{settings.API\_GATEWAY\_PORT}")  
    uvicorn.run(app, host=settings.API\_GATEWAY\_HOST, port=settings.API\_GATEWAY\_PORT)

\`\`\`

\---  
\*\*\`voulezvous-tv/api-gateway/Dockerfile\`\*\*  
\---  
\`\`\`dockerfile  
FROM python:3.11-slim

WORKDIR /app

COPY ./requirements.txt /app/requirements.txt  
RUN pip install \--no-cache-dir \-r requirements.txt

\# Copy shared library first  
COPY ./shared /app/shared

\# Copy API gateway code  
COPY ./api-gateway /app/api-gateway  
COPY ./ingest-worker/celery\_app.py /app/ingest-worker/celery\_app.py \# For sending tasks  
COPY ./ingest-worker/tasks/download.py /app/ingest-worker/tasks/download.py \# For task import

ENV PYTHONPATH /app  
ENV PYTHONUNBUFFERED 1 \# Ensures logs are sent straight to stdout/stderr

EXPOSE 8000

\# Command to run the FastAPI app using Uvicorn  
\# Use \--reload for development only  
CMD \["uvicorn", "api\_gateway.main:app", "--host", "0.0.0.0", "--port", "8000"\]  
\`\`\`

\---  
\*\*\`voulezvous-tv/.env.example\`\*\* (Copy to \`.env\` and fill for local dev)  
\---  
\`\`\`env  
\# General  
APP\_NAME="VoulezVous.TV (Dev)"  
LOG\_LEVEL="DEBUG" \# Use INFO or WARNING in prod

\# PostgreSQL  
POSTGRES\_SERVER="localhost" \# or postgresql\_voulezvous (docker-compose service name)  
POSTGRES\_PORT=5432  
POSTGRES\_USER="voulezvous"  
POSTGRES\_PASSWORD="voulezvous\_password\_dev" \# Change this\!  
POSTGRES\_DB="voulezvous\_db"  
\# DATABASE\_URL will be constructed by settings.py

\# Redis  
REDIS\_HOST="localhost" \# or redis\_voulezvous (docker-compose service name)  
REDIS\_PORT=6379  
REDIS\_DB=0  
\# REDIS\_URL will be constructed

\# MinIO (S3 Compatible)  
MINIO\_ENDPOINT="localhost:9000" \# or minio\_voulezvous:9000 (docker-compose service name)  
MINIO\_ACCESS\_KEY="minio\_access\_key\_dev" \# Change this\!  
MINIO\_SECRET\_KEY="minio\_secret\_key\_dev" \# Change this\!  
MINIO\_USE\_SSL=False  
MINIO\_BUCKET\_RAW="raw-dev"  
MINIO\_BUCKET\_READY="ready-dev"  
MINIO\_BUCKET\_AUDIO="audio-dev"

\# API Gateway  
API\_GATEWAY\_HOST="0.0.0.0"  
API\_GATEWAY\_PORT=8000  
API\_BEARER\_TOKEN="DEV\_ONLY\_SECRET\_TOKEN" \# Change this for any real deployment

\# Transcoder Service (when running locally via docker-compose)  
TRANSCODER\_HOST="transcoder\_voulezvous" \# service name in docker-compose  
TRANSCODER\_PORT=8002  
\# TRANSCODER\_URL will be constructed

\# CDN  
CDN\_BASE\_URL="http://localhost:9000" \# Points to MinIO for local dev

\# Scheduler  
SCHEDULER\_REPEAT\_WINDOW\_HOURS=24

\# Fallback video  
FALLBACK\_VIDEO\_S3\_KEY="fallback.mp4" \# Must exist in MINIO\_BUCKET\_READY

\# LLM Command (Example Ollama running locally)  
LLM\_API\_URL="http://host.docker.internal:11434/api/generate" \# For Ollama on host from Docker  
\# LLM\_API\_URL="http://ollama\_service\_name:11434/api/generate" \# If Ollama is another Docker service  
LLM\_MODEL\_NAME="llama3:8b-instruct-q5\_K\_M" \# Example Ollama model

\# Alerting (Optional for local dev)  
\# SLACK\_WEBHOOK\_URL=""  
\# ALERT\_EMAIL\_TO=""  
\# SMTP\_HOST=""  
\# SMTP\_PORT=587  
\# SMTP\_USER=""  
\# SMTP\_PASSWORD=""  
\# SMTP\_SENDER\_EMAIL=""  
\`\`\`  
\*\*Important:\*\* Create a \`.env\` file from this example and update credentials. Add \`.env\` to your \`.gitignore\`.

\---  
\*\*\`voulezvous-tv/requirements.txt\`\*\* (Common for all Python services)  
\---  
\`\`\`txt  
\# FastAPI and Uvicorn  
fastapi  
uvicorn\[standard\] \# Includes websockets, http-tools, python-multipart, etc.

\# Pydantic and Settings  
pydantic  
pydantic-settings

\# Database (PostgreSQL with async support)  
sqlalchemy\[asyncio\] \# For core SQLAlchemy and async features  
psycopg2-binary \# Sync PostgreSQL driver (needed by Alembic, some sync DB ops)  
asyncpg \# Async PostgreSQL driver  
alembic \# For database migrations

\# Celery and Redis  
celery  
redis \# For Celery broker/backend and direct Redis usage  
\# flower \# Optional: Celery monitoring tool

\# HTTP Client  
httpx

\# Logging  
loguru

\# S3 Client (MinIO)  
boto3  
botocore

\# Prometheus client  
prometheus-fastapi-instrumentator  
prometheus-client \# core client

\# FFmpeg wrapper (if used directly in Python, currently transcoder service uses subprocess)  
\# ffmpeg-python

\# For security (e.g. password hashing if you add user auth)  
\# passlib\[bcrypt\]

\# Optional: for better Celery worker performance (choose one)  
\# gevent  
\# eventlet  
\`\`\`

\---  
\*\*\`voulezvous-tv/docker-compose.yml\`\*\*  
\---  
\`\`\`yaml  
version: '3.8'

services:  
  db\_voulezvous:  
    image: postgres:15-alpine  
    container\_name: postgresql\_voulezvous  
    volumes:  
      \- postgres\_data\_voulezvous:/var/lib/postgresql/data/  
    environment:  
      POSTGRES\_USER: ${POSTGRES\_USER:-voulezvous}  
      POSTGRES\_PASSWORD: ${POSTGRES\_PASSWORD:-voulezvous\_password\_dev}  
      POSTGRES\_DB: ${POSTGRES\_DB:-voulezvous\_db}  
    ports:  
      \- "${POSTGRES\_PORT:-5432}:5432"  
    healthcheck:  
      test: \["CMD-SHELL", "pg\_isready \-U ${POSTGRES\_USER:-voulezvous} \-d ${POSTGRES\_DB:-voulezvous\_db}"\]  
      interval: 10s  
      timeout: 5s  
      retries: 5  
    restart: unless-stopped

  redis\_voulezvous:  
    image: redis:7-alpine  
    container\_name: redis\_voulezvous  
    ports:  
      \- "${REDIS\_PORT:-6379}:6379"  
    volumes:  
      \- redis\_data\_voulezvous:/data  
    healthcheck:  
      test: \["CMD", "redis-cli", "ping"\]  
      interval: 10s  
      timeout: 5s  
      retries: 5  
    restart: unless-stopped

  minio\_voulezvous:  
    image: minio/minio:latest  
    container\_name: minio\_voulezvous  
    ports:  
      \- "${MINIO\_CONSOLE\_PORT:-9001}:9001" \# MinIO Console  
      \- "${MINIO\_API\_PORT:-9000}:9000"     \# MinIO API  
    volumes:  
      \- minio\_data\_voulezvous:/data  
    environment:  
      MINIO\_ROOT\_USER: ${MINIO\_ACCESS\_KEY:-minio\_access\_key\_dev}  
      MINIO\_ROOT\_PASSWORD: ${MINIO\_SECRET\_KEY:-minio\_secret\_key\_dev}  
      MINIO\_DEFAULT\_BUCKETS: "${MINIO\_BUCKET\_RAW:-raw-dev},${MINIO\_BUCKET\_READY:-ready-dev},${MINIO\_BUCKET\_AUDIO:-audio-dev}"  
    command: server /data \--console-address ":9001"  
    healthcheck:  
      test: \["CMD", "curl", "-f", "http://localhost:9000/minio/health/live"\]  
      interval: 10s  
      timeout: 5s  
      retries: 5  
    restart: unless-stopped

  api\_gateway\_voulezvous:  
    build:  
      context: .  
      dockerfile: api-gateway/Dockerfile  
    container\_name: api\_gateway\_voulezvous  
    command: uvicorn api\_gateway.main:app \--host 0.0.0.0 \--port 8000 \--reload \# \--reload for dev  
    volumes:  
      \- ./api-gateway:/app/api-gateway  
      \- ./shared:/app/shared  
      \- ./ingest-worker:/app/ingest-worker \# For celery\_app.py and task imports  
      \- ./db:/app/db \# For Alembic access if run from container  
    ports:  
      \- "${API\_GATEWAY\_PORT:-8000}:8000"  
    environment:  
      \- PYTHONUNBUFFERED=1  
      \- LOG\_LEVEL=${LOG\_LEVEL:-DEBUG}  
      \- POSTGRES\_SERVER=db\_voulezvous  
      \- POSTGRES\_USER=${POSTGRES\_USER:-voulezvous}  
      \- POSTGRES\_PASSWORD=${POSTGRES\_PASSWORD:-voulezvous\_password\_dev}  
      \- POSTGRES\_DB=${POSTGRES\_DB:-voulezvous\_db}  
      \- REDIS\_HOST=redis\_voulezvous  
      \- MINIO\_ENDPOINT=minio\_voulezvous:9000  
      \- MINIO\_ACCESS\_KEY=${MINIO\_ACCESS\_KEY:-minio\_access\_key\_dev}  
      \- MINIO\_SECRET\_KEY=${MINIO\_SECRET\_KEY:-minio\_secret\_key\_dev}  
      \- MINIO\_BUCKET\_RAW=${MINIO\_BUCKET\_RAW:-raw-dev}  
      \- MINIO\_BUCKET\_READY=${MINIO\_BUCKET\_READY:-ready-dev}  
      \- MINIO\_BUCKET\_AUDIO=${MINIO\_BUCKET\_AUDIO:-audio-dev}  
      \- API\_BEARER\_TOKEN=${API\_BEARER\_TOKEN:-DEV\_ONLY\_SECRET\_TOKEN}  
      \- CDN\_BASE\_URL=http://localhost:${MINIO\_API\_PORT:-9000} \# MinIO URL for local dev previews  
      \- FALLBACK\_VIDEO\_S3\_KEY=${FALLBACK\_VIDEO\_S3\_KEY:-fallback.mp4}  
      \- TRANSCODER\_URL=http://transcoder\_voulezvous:8002  
      \- LLM\_API\_URL=${LLM\_API\_URL:-http://host.docker.internal:11434/api/generate} \# Ollama on host  
    depends\_on:  
      db\_voulezvous:  
        condition: service\_healthy  
      redis\_voulezvous:  
        condition: service\_healthy  
      minio\_voulezvous:  
        condition: service\_healthy  
    restart: unless-stopped

  transcoder\_voulezvous:  
    build:  
      context: .  
      dockerfile: transcoder/Dockerfile  
    container\_name: transcoder\_voulezvous  
    command: uvicorn transcode:app \--host 0.0.0.0 \--port 8002 \--reload \# \--reload for dev  
    volumes:  
      \- ./transcoder:/app \# Mount code for hot-reloading  
      \- ./shared:/app/shared  
      \# Mount a shared volume for video files if transcoder needs direct access  
      \# Or rely on paths being passed from worker (current design assumes paths are accessible where worker runs)  
      \# For Docker Compose, worker and transcoder can share volumes if needed.  
      \# The current task design passes local file paths (worker downloads, transcoder processes on same "machine" concept)  
      \# So they might need a shared volume for the temp files.  
      \- video\_processing\_temp:/mnt/video\_processing\_temp \# Example shared temp volume  
    ports:  
      \- "8002:8002"  
    environment:  
      \- PYTHONUNBUFFERED=1  
      \- LOG\_LEVEL=${LOG\_LEVEL:-DEBUG}  
      \# TRANSCODER\_PORT is used by settings.py if it needs it for itself  
      \- TRANSCODER\_PORT=8002  
    restart: unless-stopped

  ingest\_worker\_voulezvous:  
    build:  
      context: .  
      dockerfile: ingest-worker/Dockerfile  
    container\_name: ingest\_worker\_voulezvous  
    \# Command for solo worker, good for dev to see logs clearly.  
    \# For prod, use more workers/concurrency. E.g. \-P gevent \-c 4  
    command: celery \-A ingest\_worker.celery\_app worker \-l INFO \-P solo  
    volumes:  
      \- ./ingest-worker:/app/ingest-worker  
      \- ./shared:/app/shared  
      \- ./api-gateway/models:/app/api\_gateway/models \# For DB models  
      \- video\_processing\_temp:/mnt/video\_processing\_temp \# Shared temp volume with transcoder  
      \# This volume allows worker to download to a path, then transcoder can access that path.  
      \# Ensure tempfile.mkdtemp in worker tasks uses a base path within this mounted volume.  
      \# e.g., tempfile.mkdtemp(prefix="voulezvous\_raw\_", dir="/mnt/video\_processing\_temp")  
    environment:  
      \- PYTHONUNBUFFERED=1  
      \- LOG\_LEVEL=${LOG\_LEVEL:-DEBUG}  
      \- POSTGRES\_SERVER=db\_voulezvous  
      \- POSTGRES\_USER=${POSTGRES\_USER:-voulezvous}  
      \- POSTGRES\_PASSWORD=${POSTGRES\_PASSWORD:-voulezvous\_password\_dev}  
      \- POSTGRES\_DB=${POSTGRES\_DB:-voulezvous\_db}  
      \- REDIS\_HOST=redis\_voulezvous  
      \- MINIO\_ENDPOINT=minio\_voulezvous:9000  
      \- MINIO\_ACCESS\_KEY=${MINIO\_ACCESS\_KEY:-minio\_access\_key\_dev}  
      \- MINIO\_SECRET\_KEY=${MINIO\_SECRET\_KEY:-minio\_secret\_key\_dev}  
      \- MINIO\_BUCKET\_RAW=${MINIO\_BUCKET\_RAW:-raw-dev}  
      \- MINIO\_BUCKET\_READY=${MINIO\_BUCKET\_READY:-ready-dev}  
      \- MINIO\_BUCKET\_AUDIO=${MINIO\_BUCKET\_AUDIO:-audio-dev}  
      \- TRANSCODER\_URL=http://transcoder\_voulezvous:8002 \# Worker calls transcoder  
    depends\_on:  
      api\_gateway\_voulezvous: \# Depends on API GW just to ensure it's up conceptually  
        condition: service\_started \# Or healthy if GW has healthcheck  
      redis\_voulezvous:  
        condition: service\_healthy  
      minio\_voulezvous:  
        condition: service\_healthy  
      db\_voulezvous:  
        condition: service\_healthy  
      transcoder\_voulezvous:  
        condition: service\_started \# Assuming transcoder has its own healthcheck or starts fast  
    restart: unless-stopped

  scheduler\_beat\_voulezvous:  
    build:  
      context: .  
      dockerfile: scheduler-beat/Dockerfile  
    container\_name: scheduler\_beat\_voulezvous  
    command: celery \-A scheduler\_beat.beat\_app beat \-l INFO \--scheduler celery.beat.PersistentScheduler \--pidfile=/tmp/celerybeat.pid  
    volumes:  
      \- ./scheduler-beat:/app/scheduler\_beat  
      \- ./shared:/app/shared  
      \- ./api-gateway/models:/app/api\_gateway/models \# For DB models  
      \- ./ingest-worker/celery\_app.py:/app/ingest\_worker/celery\_app.py \# If reusing app definition  
      \- celerybeat\_schedule\_voulezvous:/app/celerybeat-schedule \# To persist schedule across restarts  
    environment:  
      \- PYTHONUNBUFFERED=1  
      \- LOG\_LEVEL=${LOG\_LEVEL:-DEBUG}  
      \- POSTGRES\_SERVER=db\_voulezvous  
      \- POSTGRES\_USER=${POSTGRES\_USER:-voulezvous}  
      \- POSTGRES\_PASSWORD=${POSTGRES\_PASSWORD:-voulezvous\_password\_dev}  
      \- POSTGRES\_DB=${POSTGRES\_DB:-voulezvous\_db}  
      \- REDIS\_HOST=redis\_voulezvous  
      \- SCHEDULER\_REPEAT\_WINDOW\_HOURS=${SCHEDULER\_REPEAT\_WINDOW\_HOURS:-24}  
    depends\_on:  
      redis\_voulezvous:  
        condition: service\_healthy  
      db\_voulezvous:  
        condition: service\_healthy  
      api\_gateway\_voulezvous: \# Conceptually, beat might rely on API structure  
        condition: service\_started  
    restart: unless-stopped

volumes:  
  postgres\_data\_voulezvous:  
  redis\_data\_voulezvous:  
  minio\_data\_voulezvous:  
  celerybeat\_schedule\_voulezvous:  
  video\_processing\_temp: \# Shared volume for worker and transcoder temp files

\# Note on video\_processing\_temp:  
\# Worker tasks (download, validate, mix\_audio, publish) need to be updated:  
\# \- \`tempfile.mkdtemp(prefix="...", dir="/mnt/video\_processing\_temp")\`  
\# \- This ensures that paths generated by worker are accessible by transcoder service  
\# \- And paths generated by transcoder are accessible back by worker for publish.  
\# This applies if worker and transcoder are separate containers. If they were the same process,  
\# or if transcoder was just a library within worker, this wouldn't be needed.  
\`\`\`  
\*\*Important for \`docker-compose.yml\` and tasks:\*\*  
The \`video\_processing\_temp\` volume is crucial. Update Celery tasks:  
In \`download.py\`, \`validate.py\`, \`mix\_audio.py\`, and \`publish.py\`, when creating temporary directories with \`tempfile.mkdtemp()\`, use the \`dir\` argument:  
\`temp\_dir \= tempfile.mkdtemp(prefix="voulezvous\_xyz\_", dir="/mnt/video\_processing\_temp")\`  
This ensures that the paths are within the shared volume and accessible by both \`ingest-worker\` and \`transcoder\` services.

\---  
\*\*\`voulezvous-tv/.github/workflows/ci.yml\`\*\*  
\---  
\`\`\`yaml  
name: VoulezVous.TV CI/CD

on:  
  push:  
    branches:  
      \- main  
      \- develop  
  pull\_request:  
    branches:  
      \- main  
      \- develop

env:  
  PYTHON\_VERSION: "3.11"  
  \# Docker Hub (or other registry) credentials \- Store these as GitHub Secrets  
  \# DOCKER\_USERNAME: ${{ secrets.DOCKER\_USERNAME }}  
  \# DOCKER\_PASSWORD: ${{ secrets.DOCKER\_PASSWORD }}  
  \# IMAGE\_PREFIX: yourdockerhubusername/ \# or your registry prefix

  \# For example, using GitHub Container Registry (ghcr.io)  
  REGISTRY: ghcr.io  
  IMAGE\_PREFIX: ${{ github.repository\_owner }}/voulezvous-tv \# e.g. yourusername/voulezvous-tv-  
  \# Note: IMAGE\_PREFIX for ghcr.io should be lowercase. github.repository\_owner might have caps.  
  \# So, something like: IMAGE\_PREFIX: ${{ lower(github.repository\_owner) }}/voulezvous-tv

jobs:  
  lint-and-test:  
    name: Lint & Test  
    runs-on: ubuntu-latest  
    steps:  
      \- name: Checkout code  
        uses: actions/checkout@v4

      \- name: Set up Python ${{ env.PYTHON\_VERSION }}  
        uses: actions/setup-python@v5  
        with:  
          python-version: ${{ env.PYTHON\_VERSION }}

      \- name: Install dependencies  
        run: |  
          python \-m pip install \--upgrade pip  
          pip install \-r requirements.txt  
          pip install flake8 mypy pytest pytest-asyncio pytest-cov httpx \# Test specific deps

      \- name: Lint with Flake8  
        run: |  
          flake8 . \--count \--select=E9,F63,F7,F82 \--show-source \--statistics  
          flake8 . \--count \--exit-zero \--max-complexity=10 \--max-line-length=120 \--statistics  
        
      \- name: Check typing with MyPy  
        run: |  
          \# mypy . \--ignore-missing-imports \# Run mypy on specific dirs if needed  
          mypy api-gateway/ ingest-worker/ scheduler-beat/ transcoder/ shared/ \--install-types \--non-interactive \--ignore-missing-imports \--disable-error-code=attr-defined \--disable-error-code=name-defined \--disable-error-code=import-untyped

      \- name: Run Pytest (Unit & Integration)  
        run: |  
          \# Set dummy env vars for tests if settings.py relies on them and they aren't in .env.ci  
          \# export API\_BEARER\_TOKEN="test\_token"  
          \# Add other required env vars for tests  
          \# You might need to spin up docker-compose services (db, redis, minio) for integration tests  
          \# For now, assuming tests mock these or run against stubs  
          pytest \-vv \--cov=. \--cov-report=xml \--cov-report=term-missing \-k "not integration" \# Run unit tests  
          \# pytest \-vv \-m integration \# Run integration tests (if marked with @pytest.mark.integration)

  build-and-push-images:  
    name: Build & Push Docker Images  
    runs-on: ubuntu-latest  
    needs: lint-and-test  
    if: github.event\_name \== 'push' && (github.ref \== 'refs/heads/main' || github.ref \== 'refs/heads/develop')  
    permissions:  
      contents: read  
      packages: write \# Needed for ghcr.io  
        
    strategy:  
      matrix:  
        service: \[api-gateway, ingest-worker, scheduler-beat, transcoder\]

    steps:  
      \- name: Checkout code  
        uses: actions/checkout@v4

      \- name: Set up Docker Buildx  
        uses: docker/setup-buildx-action@v3

      \- name: Log in to GitHub Container Registry  
        uses: docker/login-action@v3  
        with:  
          registry: ${{ env.REGISTRY }}  
          username: ${{ github.actor }}  
          password: ${{ secrets.GITHUB\_TOKEN }}

      \# \- name: Log in to Docker Hub (alternative)  
      \#   uses: docker/login-action@v3  
      \#   with:  
      \#     username: ${{ env.DOCKER\_USERNAME }}  
      \#     password: ${{ env.DOCKER\_PASSWORD }}  
        
      \- name: Determine Image Tag  
        id: image\_meta  
        run: |  
          BRANCH\_NAME=$(echo "${{ github.ref\_name }}" | sed 's/\[^a-zA-Z0-9.-\]/-/g')  
          SHORT\_SHA=$(echo "${{ github.sha }}" | cut \-c1-7)  
          if \[ "${{ github.ref\_name }}" \== "main" \]; then  
            TAG="latest"  
          else  
            TAG="${BRANCH\_NAME}-${SHORT\_SHA}"  
          fi  
          echo "IMAGE\_TAG=${TAG}" \>\> $GITHUB\_OUTPUT  
          \# Sanitize owner name for ghcr.io (lowercase)  
          OWNER\_LOWER=$(echo "${{ github.repository\_owner }}" | tr '\[:upper:\]' '\[:lower:\]')  
          echo "OWNER\_LOWER=${OWNER\_LOWER}" \>\> $GITHUB\_OUTPUT

      \- name: Build and push Docker image \- ${{ matrix.service }}  
        uses: docker/build-push-action@v5  
        with:  
          context: .  
          file: ./${{ matrix.service }}/Dockerfile  
          push: true  
          tags: |  
            ${{ env.REGISTRY }}/${{ steps.image\_meta.outputs.OWNER\_LOWER }}/voulezvous-tv-${{ matrix.service }}:${{ steps.image\_meta.outputs.IMAGE\_TAG }}  
          cache-from: type=gha  
          cache-to: type=gha,mode=max  
          \# build-args: | \# If your Dockerfiles need build args  
          \#   SOME\_ARG=value

  deploy-to-kubernetes:  
    name: Deploy to Kubernetes (GitOps Placeholder)  
    runs-on: ubuntu-latest  
    needs: build-and-push-images  
    if: github.event\_name \== 'push' && github.ref \== 'refs/heads/main' \# Only for main branch pushes  
    environment: production \# If you set up GitHub environments  
      
    steps:  
      \- name: Checkout code  
        uses: actions/checkout@v4

      \- name: Configure K8s (Example \- replace with your actual setup)  
        \# uses: azure/k8s-set-context@v3 \# For AKS  
        \# uses: aws-actions/configure-aws-credentials@v4 and aws-actions/amazon-eks-cluster@v1 \# For EKS  
        \# uses: google-github-actions/auth@v2 and google-github-actions/get-gke-credentials@v1 \# For GKE  
        run: |  
          echo "KUBECONFIG\_CONTENT\_BASE64='${{ secrets.KUBECONFIG\_PROD }}'" \> .kubeconfig\_env  
          echo "KUBECONFIG\_CONTENT=$(echo $KUBECONFIG\_CONTENT\_BASE64 | base64 \--decode)" \>\> .kubeconfig\_env  
          echo $KUBECONFIG\_CONTENT \> ./kubeconfig  
          export KUBECONFIG=./kubeconfig  
          kubectl version \--client  
          echo "Simulating Kubernetes context setup."

      \- name: Determine Image Tag for Helm  
        id: image\_meta\_helm  
        run: |  
          \# For 'main' branch, we use 'latest'. For others, branch-sha.  
          \# This logic should match the build-and-push-images job for consistency.  
          if \[ "${{ github.ref\_name }}" \== "main" \]; then  
            TAG="latest"  
          else  
            BRANCH\_NAME=$(echo "${{ github.ref\_name }}" | sed 's/\[^a-zA-Z0-9.-\]/-/g')  
            SHORT\_SHA=$(echo "${{ github.sha }}" | cut \-c1-7)  
            TAG="${BRANCH\_NAME}-${SHORT\_SHA}"  
          fi  
          echo "IMAGE\_TAG=${TAG}" \>\> $GITHUB\_OUTPUT  
          OWNER\_LOWER=$(echo "${{ github.repository\_owner }}" | tr '\[:upper:\]' '\[:lower:\]')  
          echo "OWNER\_LOWER=${OWNER\_LOWER}" \>\> $GITHUB\_OUTPUT

      \- name: Update Helm Chart Values (GitOps Simulation)  
        run: |  
          \# In a true GitOps flow (e.g., with ArgoCD or Flux), you'd commit changes  
          \# to a manifest repository, or update image tags in a values file there.  
          \# This step simulates preparing for a direct Helm upgrade.  
          echo "Simulating update of image tags in Helm values for GitOps."  
          \# Example: yq eval '.apiGateway.image.tag \= "${{ steps.image\_meta\_helm.outputs.IMAGE\_TAG }}"' \-i charts/voulezvous-tv/values-prod.yaml  
          \# For simplicity, we'll pass \--set or a values file to helm upgrade directly

      \- name: Helm Upgrade  
        run: |  
          helm version  
          echo "Simulating Helm upgrade..."  
          \# helm upgrade \--install voulezvous charts/voulezvous-tv \\  
          \#   \-f charts/voulezvous-tv/values-prod.yaml \\  
          \#   \--namespace voulezvous \--create-namespace \\  
          \#   \--set apiGateway.image.repository=${{ env.REGISTRY }}/${{ steps.image\_meta\_helm.outputs.OWNER\_LOWER }}/voulezvous-tv-api-gateway \\  
          \#   \--set apiGateway.image.tag=${{ steps.image\_meta\_helm.outputs.IMAGE\_TAG }} \\  
          \#   \--set ingestWorker.image.repository=${{ env.REGISTRY }}/${{ steps.image\_meta\_helm.outputs.OWNER\_LOWER }}/voulezvous-tv-ingest-worker \\  
          \#   \--set ingestWorker.image.tag=${{ steps.image\_meta\_helm.outputs.IMAGE\_TAG }} \\  
          \#   \# ... and so on for other services  
          \#   \--wait \--timeout 5m  
          echo "Helm upgrade simulation complete."  
          \# Ensure KUBECONFIG is set if running actual helm commands.

  smoke-test:  
    name: Smoke Test Production  
    runs-on: ubuntu-latest  
    needs: deploy-to-kubernetes  
    if: github.event\_name \== 'push' && github.ref \== 'refs/heads/main'  
      
    steps:  
      \- name: Wait for deployment rollout (if needed)  
        run: |  
          echo "Simulating wait for K8s rollout..."  
          sleep 60 \# Placeholder

      \- name: Run smoke test against /videos/next  
        run: |  
          \# Replace YOUR\_PROD\_INGRESS\_URL with the actual URL  
          \# PROD\_URL="https://voulezvous.tv" \# or your actual ingress URL from K8s  
          \# response\_code=$(curl \-s \-o /dev/null \-w "%{http\_code}" $PROD\_URL/videos/next)  
          \# if \[ "$response\_code" \-eq 200 \]; then  
          \#   echo "/videos/next returned 200 OK."  
          \# else  
          \#   echo "/videos/next returned $response\_code. Smoke test failed."  
          \#   exit 1  
          \# fi  
          echo "Simulating smoke test: curl \-I https://your.production.url/videos/next"  
          echo "Smoke test simulation passed."  
\`\`\`  
\*\*CI/CD Notes:\*\*  
\*   You need to store \`KUBECONFIG\_PROD\` (base64 encoded kubeconfig for your cluster) and potentially \`DOCKER\_USERNAME\`/\`DOCKER\_PASSWORD\` as GitHub Secrets in your repository settings.  
\*   The \`IMAGE\_PREFIX\` needs to be adjusted for your container registry (e.g., Docker Hub username or \`ghcr.io/your\_gh\_username\_or\_org\`).  
\*   The Helm deployment part is simulated. For a real GitOps flow with ArgoCD/Flux, you'd commit updated image tags to a separate Git repository that your GitOps tool monitors. For direct Helm, you'd use \`helm upgrade\`.  
\*   The MyPy command is permissive (\`--ignore-missing-imports\`, some disabled error codes) to get started. You'd want to tighten this over time by adding stubs or types.

\---  
\*\*\`voulezvous-tv/charts/voulezvous-tv/Chart.yaml\`\*\*  
\---  
\`\`\`yaml  
apiVersion: v2  
name: voulezvous-tv  
description: A Helm chart for deploying the VoulezVous.TV backend microservices.  
type: application  
version: 0.1.0 \# Chart version  
appVersion: "1.0.0" \# Application version (matches API Gateway version or overall system version)

dependencies:  
  \- name: postgresql  
    version: "12.x.x" \# Use a version compatible with your needs  
    repository: "https://charts.bitnami.com/bitnami"  
    condition: postgresql.enabled \# Allows disabling if using external PostgreSQL  
  \- name: redis  
    version: "17.x.x" \# Use a version compatible  
    repository: "https://charts.bitnami.com/bitnami"  
    condition: redis.enabled  
  \- name: minio  
    version: "11.x.x" \# Use a version compatible  
    repository: "https://charts.min.io/" \# Or Bitnami's MinIO chart  
    condition: minio.enabled  
\# Consider Prometheus, Grafana, Loki as dependencies if deploying them via this chart.  
\# Or deploy them separately.  
\`\`\`  
\*\*Run \`helm dependency update ./charts/voulezvous-tv\` to fetch dependencies.\*\*

\---  
\*\*\`voulezvous-tv/charts/voulezvous-tv/values.yaml\`\*\* (Default values)  
\---  
\`\`\`yaml  
\# Default values for voulezvous-tv.  
\# This is a YAML-formatted file.  
\# Declare variables to be passed into your templates.

replicaCount: 1 \# Default replica count for stateless services

imagePullSecrets: \[\]  
\# \- name: my-registry-secret

global:  
  \# Global image registry if all images are from the same place  
  \# imageRegistry: ghcr.io/your-owner  
  \# Global image pull policy  
  imagePullPolicy: IfNotPresent \# Use Always for :latest or during active dev  
  logLevel: "INFO"  
  pythonUnbuffered: "1"  
    
  \# Shared environment variables  
  postgres:  
    host: "{{ .Release.Name }}-postgresql" \# Uses the Helm-deployed PostgreSQL by default  
    port: 5432  
    user: "voulezvous"  
    \# passwordSecret: "voulezvous-postgresql-secret" \# Name of K8s secret for password  
    \# passwordKey: "postgresql-password"  
    db: "voulezvous\_db"  
  redis:  
    host: "{{ .Release.Name }}-redis-master" \# Uses Helm-deployed Redis  
    port: 6379  
    db: 0  
  minio:  
    endpoint: "{{ .Release.Name }}-minio:9000" \# Uses Helm-deployed MinIO  
    \# accessKeySecret: "voulezvous-minio-secret"  
    \# accessKeyKey: "accesskey"  
    \# secretKeySecret: "voulezvous-minio-secret"  
    \# secretKeyKey: "secretkey"  
    useSsl: false  
    bucketRaw: "raw"  
    bucketReady: "ready"  
    bucketAudio: "audio"  
    
  cdnBaseUrl: "http://minio.example.com" \# Change to your actual CDN or MinIO Ingress  
  fallbackVideoS3Key: "fallback.mp4"

\# \--- Individual Service Configurations \---  
apiGateway:  
  name: api-gateway  
  replicaCount: 2  
  image:  
    repository: ghcr.io/your-owner-lowercase/voulezvous-tv-api-gateway \# CHANGE THIS  
    tag: "latest" \# Or specific version  
  service:  
    type: ClusterIP  
    port: 8000  
  ingress:  
    enabled: true  
    className: "nginx" \# Or your ingress controller class  
    annotations:  
      cert-manager.io/cluster-issuer: "letsencrypt-prod" \# If using cert-manager  
      nginx.ingress.kubernetes.io/proxy-body-size: "500m" \# For video uploads  
      \# Add other relevant NGINX annotations  
    hosts:  
      \- host: voulezvous.local \# Change to your domain  
        paths:  
          \- path: /  
            pathType: ImplementationSpecific  
    tls:  
     \- secretName: voulezvous-tv-tls \# Cert-manager will create this  
       hosts:  
         \- voulezvous.local \# Change to your domain  
  resources:  
    limits:  
      cpu: 500m  
      memory: 512Mi  
    requests:  
      cpu: 200m  
      memory: 256Mi  
  hpa:  
    enabled: false  
    minReplicas: 2  
    maxReplicas: 5  
    targetCPUUtilizationPercentage: 70  
  \# Extra environment variables for API Gateway  
  extraEnv:  
    API\_BEARER\_TOKEN: "OVERRIDE\_IN\_VALUES\_PROD\_OR\_SECRET"  
    \# LLM\_API\_URL: "http://your-llm-service/api"

transcoder:  
  name: transcoder  
  replicaCount: 1 \# Can be scaled based on load  
  image:  
    repository: ghcr.io/your-owner-lowercase/voulezvous-tv-transcoder \# CHANGE THIS  
    tag: "latest"  
  service:  
    type: ClusterIP \# Internal service, called by ingest-worker  
    port: 8002  
  resources: \# Transcoding is resource intensive  
    limits:  
      cpu: "2" \# 2 CPU cores  
      memory: "4Gi"  
    requests:  
      cpu: "1"  
      memory: "2Gi"  
  hpa:  
    enabled: false  
    minReplicas: 1  
    maxReplicas: 3  
    \# Target memory if CPU is not the main bottleneck for scaling  
    \# targetMemoryUtilizationPercentage: 70  
  extraEnv: {}  
  \# Shared volume for temporary video files if needed with worker  
  \# persistence:  
  \#   enabled: true  
  \#   existingClaim: video-processing-pvc \# Name of a shared PVC

ingestWorker:  
  name: ingest-worker  
  replicaCount: 2 \# Adjust based on expected upload volume  
  image:  
    repository: ghcr.io/your-owner-lowercase/voulezvous-tv-ingest-worker \# CHANGE THIS  
    tag: "latest"  
  \# Celery command can be overridden here if needed  
  \# command: \["celery", "-A", "ingest\_worker.celery\_app", "worker", "-l", "INFO", "-P", "gevent", "-c", "4"\]  
  resources:  
    limits:  
      cpu: "1"  
      memory: "2Gi"  
    requests:  
      cpu: "500m"  
      memory: "1Gi"  
  hpa: \# Celery workers can be scaled with KEDA based on queue length, or HPA on CPU/Mem  
    enabled: false  
    minReplicas: 2  
    maxReplicas: 10  
    targetCPUUtilizationPercentage: 70  
  extraEnv:  
    TRANSCODER\_URL: "http://{{ .Release.Name }}-transcoder:8002"  
  \# persistence: \# For shared temp volume  
  \#   enabled: true  
  \#   existingClaim: video-processing-pvc

schedulerBeat:  
  name: scheduler-beat  
  replicaCount: 1 \# Celery Beat should run as a singleton  
  image:  
    repository: ghcr.io/your-owner-lowercase/voulezvous-tv-scheduler-beat \# CHANGE THIS  
    tag: "latest"  
  resources:  
    limits:  
      cpu: 200m  
      memory: 256Mi  
    requests:  
      cpu: 100m  
      memory: 128Mi  
  extraEnv:  
    SCHEDULER\_REPEAT\_WINDOW\_HOURS: "24"  
  \# persistence: \# For celerybeat-schedule file  
  \#   enabled: true  
  \#   mountPath: /app/celerybeat-schedule \# This should match where beat.py expects it if using PersistentScheduler file  
  \#   size: 10Mi

\# \--- Dependency Chart Configurations \---  
\# These are enabled by default. Set \`enabled: false\` to use external services.

postgresql:  
  enabled: true  
  auth:  
    username: "voulezvous"  
    \# password: "YOUR\_POSTGRES\_PASSWORD" \# Set in values-prod.yaml or via \--set  
    database: "voulezvous\_db"  
  primary:  
    persistence:  
      enabled: true  
      size: 8Gi  
  \# fullnameOverride: "{{ .Release.Name }}-postgresql" \# Already handled by Bitnami chart structure

redis:  
  enabled: true  
  \# auth:  
  \#   enabled: true  
  \#   password: "YOUR\_REDIS\_PASSWORD" \# Set in values-prod.yaml or via \--set  
  master:  
    persistence:  
      enabled: true  
      size: 2Gi  
  \# fullnameOverride: "{{ .Release.Name }}-redis"

minio:  
  enabled: true  
  \# These should be set via \--set or a values-prod.yaml and stored as secrets  
  \# accessKey: "YOUR\_MINIO\_ACCESS\_KEY"  
  \# secretKey: "YOUR\_MINIO\_SECRET\_KEY"  
  defaultBuckets: "raw,ready,audio" \# Buckets to create on startup  
  persistence:  
    enabled: true  
    size: 50Gi \# Adjust based on expected video storage  
  \# fullnameOverride: "{{ .Release.Name }}-minio"  
  \# service:  
  \#   port: 9000  
  \# apiIngress:  
  \#   enabled: false \# If you want to expose MinIO API via ingress  
  \# consoleIngress:  
  \#   enabled: false \# If you want to expose MinIO Console via ingress

\# \--- Observability (Placeholder \- deploy separately or add charts) \---  
prometheus:  
  enabled: false \# Example: helm install prometheus prometheus-community/prometheus  
  \# Configure scraping for your services

grafana:  
  enabled: false \# Example: helm install grafana grafana/grafana  
  \# Add datasources (Prometheus, Loki) and dashboards

loki:  
  enabled: false \# Example: helm install loki grafana/loki-stack  
  \# Promtail will be needed on nodes to ship logs

\# \--- Secrets Management \---  
\# Use Kubernetes secrets for sensitive data.  
\# For GitOps, consider Sealed Secrets or SOPS.  
\# Example: create a secret manually:  
\# kubectl create secret generic voulezvous-secrets \\  
\#   \--from-literal=API\_BEARER\_TOKEN='your\_strong\_token' \\  
\#   \--from-literal=POSTGRES\_PASSWORD='your\_db\_password' \\  
\#   \# ... etc.  
\# Then reference these in deployments using secretKeyRef.

\# This values.yaml provides a basic structure. You'll need to create:  
\# \- templates/\_helpers.tpl  
\# \- templates/deployment-apigateway.yaml (and for other services)  
\# \- templates/service-apigateway.yaml (and for other services)  
\# \- templates/ingress-apigateway.yaml  
\# \- templates/hpa-apigateway.yaml (and for others if enabled)  
\# \- templates/configmap.yaml (for shared non-sensitive config)  
\# \- templates/secrets.yaml (if managing secrets directly, though SOPS/SealedSecrets is better)  
\`\`\`  
\*\*\`voulezvous-tv/charts/voulezvous-tv/values-prod.yaml\`\*\* (Example overrides for production)  
\`\`\`yaml  
\# Production specific values for voulezvous-tv  
global:  
  imagePullPolicy: Always  
  logLevel: "INFO"  
  \# imageRegistry: ghcr.io/your-prod-owner \# Or your production registry  
  cdnBaseUrl: "https://cdn.voulezvous.tv" \# Your actual CDN URL  
    
  \# Production database, redis, minio would likely be external or managed services  
  \# postgres:  
  \#   host: "prod-rds-instance.xxxx.region.rds.amazonaws.com"  
  \#   passwordSecret: "prod-postgres-credentials"   
  \# redis:  
  \#   host: "prod-elasticache-redis.xxxx.cache.amazonaws.com"  
  \#   \# passwordSecret: "prod-redis-credentials"  
  \# minio: \# Or S3 direct  
  \#   endpoint: "s3.amazonaws.com"  
  \#   accessKeySecret: "prod-s3-credentials"  
  \#   secretKeySecret: "prod-s3-credentials"  
  \#   useSsl: true

apiGateway:  
  replicaCount: 3  
  image:  
    tag: "stable" \# Or specific production tag  
  ingress:  
    enabled: true  
    hosts:  
      \- host: api.voulezvous.tv \# Production domain  
        paths:  
          \- path: /  
            pathType: ImplementationSpecific  
    tls:  
     \- secretName: voulezvous-tv-api-tls  
       hosts:  
         \- api.voulezvous.tv  
  hpa:  
    enabled: true  
  extraEnv:  
    \# API\_BEARER\_TOKEN will come from a K8s secret in production  
    \# Example:  
    \#   \- name: API\_BEARER\_TOKEN  
    \#     valueFrom:  
    \#       secretKeyRef:  
    \#         name: voulezvous-app-secrets  
    \#         key: api-bearer-token  
    LLM\_API\_URL: "https://your-production-llm-service/api"

\# Override other service settings (replicas, resources, image tags) for production

\# For dependencies, you might disable them if using managed services:  
postgresql:  
  enabled: false \# Assuming external/managed PostgreSQL for prod  
redis:  
  enabled: false   \# Assuming external/managed Redis for prod  
minio:  
  enabled: false   \# Assuming external/managed S3 for prod (or dedicated MinIO cluster)

\# Secrets would be managed via SOPS or Sealed Secrets and applied outside Helm values directly for prod.  
\# This file shows how you would override values for a 'prod' environment.  
\`\`\`

\---  
\*\*Helm Chart Templates (\`voulezvous-tv/charts/voulezvous-tv/templates/\`)\*\*

This would involve creating several files. I'll provide a generic deployment and service template that you can adapt for each microservice.

\*\*\`voulezvous-tv/charts/voulezvous-tv/templates/\_helpers.tpl\`\*\*  
\`\`\`helm  
{{/\*  
Expand the name of the chart.  
\*/}}  
{{- define "voulezvous-tv.name" \-}}  
{{- default .Chart.Name .Values.nameOverride | trunc 63 | trimSuffix "-" }}  
{{- end }}

{{/\*  
Create a default fully qualified app name.  
We truncate at 63 chars because some Kubernetes name fields are limited to this (by the DNS naming spec).  
If release name contains chart name it will be used as a full name.  
\*/}}  
{{- define "voulezvous-tv.fullname" \-}}  
{{- if .Values.fullnameOverride }}  
{{- .Values.fullnameOverride | trunc 63 | trimSuffix "-" }}  
{{- else }}  
{{- $name := default .Chart.Name .Values.nameOverride }}  
{{- if contains $name .Release.Name }}  
{{- .Release.Name | trunc 63 | trimSuffix "-" }}  
{{- else }}  
{{- printf "%s-%s" .Release.Name $name | trunc 63 | trimSuffix "-" }}  
{{- end }}  
{{- end }}  
{{- end }}

{{/\*  
Create chart name and version as used by the chart label.  
\*/}}  
{{- define "voulezvous-tv.chart" \-}}  
{{- printf "%s-%s" .Chart.Name .Chart.Version | replace "+" "\_" | trunc 63 | trimSuffix "-" }}  
{{- end }}

{{/\*  
Common labels  
\*/}}  
{{- define "voulezvous-tv.labels" \-}}  
helm.sh/chart: {{ include "voulezvous-tv.chart" . }}  
{{ include "voulezvous-tv.selectorLabels" . }}  
{{- if .Chart.AppVersion }}  
app.kubernetes.io/version: {{ .Chart.AppVersion | quote }}  
{{- end }}  
app.kubernetes.io/managed-by: {{ .Release.Service }}  
{{- end }}

{{/\*  
Selector labels  
\*/}}  
{{- define "voulezvous-tv.selectorLabels" \-}}  
app.kubernetes.io/name: {{ include "voulezvous-tv.name" . }}  
app.kubernetes.io/instance: {{ .Release.Name }}  
{{- end }}

{{/\*  
Create the name of the service account to use  
\*/}}  
{{- define "voulezvous-tv.serviceAccountName" \-}}  
{{- if .Values.serviceAccount.create }}  
{{- default (include "voulezvous-tv.fullname" .) .Values.serviceAccount.name }}  
{{- else }}  
{{- default "default" .Values.serviceAccount.name }}  
{{- end }}  
{{- end }}

{{/\*  
Return the appropriate apiVersion for deployment.  
\*/}}  
{{- define "deployment.apiVersion" \-}}  
{{- if semverCompare "\>=1.9-0" .Capabilities.KubeVersion.GitVersion \-}}  
apps/v1  
{{- else \-}}  
apps/v1beta2  
{{- end }}  
{{- end \-}}

{{/\*  
 voulevezvous common environment variables  
\*/}}  
{{- define "voulezvous-tv.common-env-vars" }}  
\- name: PYTHONUNBUFFERED  
  value: {{ .Values.global.pythonUnbuffered | quote }}  
\- name: LOG\_LEVEL  
  value: {{ .Values.global.logLevel | quote }}  
\- name: POSTGRES\_SERVER  
  value: {{ .Values.global.postgres.host | quote }}  
\- name: POSTGRES\_PORT  
  value: {{ .Values.global.postgres.port | quote }}  
\- name: POSTGRES\_USER  
  value: {{ .Values.global.postgres.user | quote }}  
\- name: POSTGRES\_DB  
  value: {{ .Values.global.postgres.db | quote }}  
\- name: REDIS\_HOST  
  value: {{ .Values.global.redis.host | quote }}  
\- name: REDIS\_PORT  
  value: {{ .Values.global.redis.port | quote }}  
\- name: REDIS\_DB  
  value: {{ .Values.global.redis.db | quote }}  
\- name: MINIO\_ENDPOINT  
  value: {{ .Values.global.minio.endpoint | quote }}  
\- name: MINIO\_USE\_SSL  
  value: {{ .Values.global.minio.useSsl | quote }}  
\- name: MINIO\_BUCKET\_RAW  
  value: {{ .Values.global.minio.bucketRaw | quote }}  
\- name: MINIO\_BUCKET\_READY  
  value: {{ .Values.global.minio.bucketReady | quote }}  
\- name: MINIO\_BUCKET\_AUDIO  
  value: {{ .Values.global.minio.bucketAudio | quote }}  
\# Secrets should be mounted from K8s secrets  
\- name: POSTGRES\_PASSWORD  
  valueFrom:  
    secretKeyRef:  
      name: {{ printf "%s-postgresql" .Release.Name }} \# Secret created by Bitnami PostgreSQL chart  
      key: postgresql-password  
      optional: {{ ternary "false" "true" .Values.postgresql.enabled }} \# Optional if postgresql is disabled  
\- name: MINIO\_ACCESS\_KEY  
  valueFrom:  
    secretKeyRef:  
      name: {{ printf "%s-minio" .Release.Name }} \# Secret created by Bitnami MinIO chart (or official)  
      key: {{ ternary "rootUser" "accesskey" (eq .Chart.Name "minio") }} \# Bitnami vs Official MinIO chart key names differ  
      optional: {{ ternary "false" "true" .Values.minio.enabled }}  
\- name: MINIO\_SECRET\_KEY  
  valueFrom:  
    secretKeyRef:  
      name: {{ printf "%s-minio" .Release.Name }}  
      key: {{ ternary "rootPassword" "secretkey" (eq .Chart.Name "minio") }}  
      optional: {{ ternary "false" "true" .Values.minio.enabled }}  
{{- if .Values.global.redis.passwordSecret }}  
\- name: REDIS\_PASSWORD  
  valueFrom:  
    secretKeyRef:  
      name: {{ .Values.global.redis.passwordSecret }}  
      key: {{ .Values.global.redis.passwordKey | default "redis-password" }}  
{{- end }}  
{{- end \-}}  
\`\`\`

\*\*\`voulezvous-tv/charts/voulezvous-tv/templates/deployment.yaml\`\*\* (Generic, adapt per service)  
\`\`\`helm  
{{- $services := dict "apiGateway" .Values.apiGateway "ingestWorker" .Values.ingestWorker "schedulerBeat" .Values.schedulerBeat "transcoder" .Values.transcoder \-}}  
{{- range $serviceName, $serviceValues := $services }}  
{{- if $serviceValues.enabled | default true }}  
\---  
apiVersion: {{ template "deployment.apiVersion" $ }}  
kind: Deployment  
metadata:  
  name: {{ include "voulezvous-tv.fullname" $ }}-{{ $serviceValues.name }}  
  labels:  
    {{- include "voulezvous-tv.labels" $ | nindent 4 }}  
    app.kubernetes.io/component: {{ $serviceValues.name }}  
spec:  
  replicas: {{ $serviceValues.replicaCount }}  
  selector:  
    matchLabels:  
      {{- include "voulezvous-tv.selectorLabels" $ | nindent 6 }}  
      app.kubernetes.io/component: {{ $serviceValues.name }}  
  template:  
    metadata:  
      labels:  
        {{- include "voulezvous-tv.selectorLabels" $ | nindent 8 }}  
        app.kubernetes.io/component: {{ $serviceValues.name }}  
      annotations:  
        checksum/config: {{ include (print $.Template.BasePath "/configmap.yaml") . | sha256sum }}  
        \# Add other annotations like Prometheus scrape here if needed  
        prometheus.io/scrape: "true"  
        prometheus.io/path: "/metrics" \# If applicable, e.g. for API Gateway  
        prometheus.io/port: {{ $serviceValues.service.port | quote }} \# If applicable  
    spec:  
      {{- with $.Values.imagePullSecrets }}  
      imagePullSecrets:  
        {{- toYaml . | nindent 8 }}  
      {{- end }}  
      serviceAccountName: {{ include "voulezvous-tv.serviceAccountName" $ }}  
      securityContext:  
        {{- toYaml $.Values.podSecurityContext | nindent 8 }}  
      containers:  
        \- name: {{ $serviceValues.name }}  
          securityContext:  
            {{- toYaml $.Values.securityContext | nindent 12 }}  
          image: "{{ $serviceValues.image.repository }}:{{ $serviceValues.image.tag | default $.Chart.AppVersion }}"  
          imagePullPolicy: {{ $serviceValues.image.pullPolicy | default $.Values.global.imagePullPolicy }}  
          {{- if $serviceValues.command }}  
          command: {{- toYaml $serviceValues.command | nindent 12 }}  
          {{- end }}  
          ports:  
            \- name: http  
              containerPort: {{ $serviceValues.service.port }}  
              protocol: TCP  
          {{- if eq $serviceValues.name "apiGateway" }}  
          livenessProbe:  
            httpGet:  
              path: / \# Health check endpoint for API gateway  
              port: http  
            initialDelaySeconds: 30  
            periodSeconds: 15  
          readinessProbe:  
            httpGet:  
              path: /  
              port: http  
            initialDelaySeconds: 10  
            periodSeconds: 10  
          {{- else if eq $serviceValues.name "transcoder" }}  
          livenessProbe:  
            httpGet:  
              path: /health \# Health check endpoint for transcoder  
              port: http  
            initialDelaySeconds: 20  
            periodSeconds: 20  
          readinessProbe:  
            httpGet:  
              path: /health  
              port: http  
            initialDelaySeconds: 15  
            periodSeconds: 10  
          {{- else }} \# For workers/beat, a simpler TCP probe or command-based probe might be better  
          livenessProbe:  
            tcpSocket:  
              port: {{ $serviceValues.service.port | default 80 }} \# Default if service has a port defined  
            initialDelaySeconds: 60 \# Workers might take longer to start/connect  
            periodSeconds: 30  
          readinessProbe:  
            tcpSocket:  
              port: {{ $serviceValues.service.port | default 80 }}  
            initialDelaySeconds: 30  
            periodSeconds: 20  
          {{- end }}  
          resources:  
            {{- toYaml $serviceValues.resources | nindent 12 }}  
          env:  
            {{- include "voulezvous-tv.common-env-vars" $ | nindent 12 }}  
            \# Service-specific ENV vars  
            {{- if eq $serviceValues.name "apiGateway" }}  
            \- name: API\_GATEWAY\_PORT  
              value: {{ $serviceValues.service.port | quote }}  
            \- name: CDN\_BASE\_URL  
              value: {{ $.Values.global.cdnBaseUrl | quote }}  
            \- name: FALLBACK\_VIDEO\_S3\_KEY  
              value: {{ $.Values.global.fallbackVideoS3Key | quote }}  
            \# API\_BEARER\_TOKEN should come from a secret  
            \- name: API\_BEARER\_TOKEN  
              valueFrom:  
                secretKeyRef:  
                  name: {{ include "voulezvous-tv.fullname" $ }}-app-secrets  
                  key: api-bearer-token  
            {{- if $serviceValues.extraEnv.LLM\_API\_URL }}  
            \- name: LLM\_API\_URL  
              value: {{ $serviceValues.extraEnv.LLM\_API\_URL | quote }}  
            {{- end }}  
            {{- end }}  
            {{- if eq $serviceValues.name "ingestWorker" }}  
            \- name: TRANSCODER\_URL  
              value: "http://{{ include "voulezvous-tv.fullname" $ }}-transcoder:{{ $.Values.transcoder.service.port }}"  
            {{- end }}  
            {{- if eq $serviceValues.name "schedulerBeat" }}  
            \- name: SCHEDULER\_REPEAT\_WINDOW\_HOURS  
              value: {{ $serviceValues.extraEnv.SCHEDULER\_REPEAT\_WINDOW\_HOURS | default "24" | quote }}  
            {{- end }}  
            {{- if eq $serviceValues.name "transcoder" }}  
            \- name: TRANSCODER\_PORT  
              value: {{ $serviceValues.service.port | quote }}  
            {{- end }}  
            {{- range $k, $v := $serviceValues.extraEnv }}  
            {{- if kindIs "string" $v }}  
            \- name: {{ $k }}  
              value: {{ $v | quote }}  
            {{- else }}  
            \- name: {{ $k }}  
              valueFrom: {{ $v | toYaml | nindent 16 }}  
            {{- end }}  
            {{- end }}  
          {{- if $serviceValues.persistence.enabled }}  
          volumeMounts:  
            \- name: data \# For celerybeat-schedule or shared temp  
              mountPath: {{ $serviceValues.persistence.mountPath }}  
          {{- end }}  
      {{- with $.Values.nodeSelector }}  
      nodeSelector:  
        {{- toYaml . | nindent 8 }}  
      {{- end }}  
      {{- with $.Values.affinity }}  
      affinity:  
        {{- toYaml . | nindent 8 }}  
      {{- end }}  
      {{- with $.Values.tolerations }}  
      tolerations:  
        {{- toYaml . | nindent 8 }}  
      {{- end }}  
      {{- if $serviceValues.persistence.enabled }}  
      volumes:  
        \- name: data  
        {{- if $serviceValues.persistence.existingClaim }}  
          persistentVolumeClaim:  
            claimName: {{ $serviceValues.persistence.existingClaim }}  
        {{- else }}  
          persistentVolumeClaim:  
            claimName: {{ include "voulezvous-tv.fullname" $ }}-{{ $serviceValues.name }}  
        {{- end }}  
      {{- end }}  
{{- end }}  
{{- end }}  
\`\`\`  
\*\*Note on \`deployment.yaml\`:\*\*  
\*   This is a single template that iterates over service definitions in \`values.yaml\`.  
\*   It assumes a naming convention for secrets created by dependency charts (e.g., \`{{ .Release.Name }}-postgresql\`).  
\*   You'll need to adjust secret names/keys if your dependency charts create them differently or if you use external services.  
\*   \`API\_BEARER\_TOKEN\` is expected to be in a secret named \`{{ include "voulezvous-tv.fullname" . }}-app-secrets\`.

\*\*\`voulezvous-tv/charts/voulezvous-tv/templates/service.yaml\`\*\*  
\`\`\`helm  
{{- $services := dict "apiGateway" .Values.apiGateway "transcoder" .Values.transcoder \-}}  
{{- range $serviceName, $serviceValues := $services }}  
{{- if and ($serviceValues.enabled | default true) $serviceValues.service }}  
\---  
apiVersion: v1  
kind: Service  
metadata:  
  name: {{ include "voulezvous-tv.fullname" $ }}-{{ $serviceValues.name }}  
  labels:  
    {{- include "voulezvous-tv.labels" $ | nindent 4 }}  
    app.kubernetes.io/component: {{ $serviceValues.name }}  
spec:  
  type: {{ $serviceValues.service.type }}  
  ports:  
    \- port: {{ $serviceValues.service.port }}  
      targetPort: http \# Assumes container port is named 'http'  
      protocol: TCP  
      name: http  
  selector:  
    {{- include "voulezvous-tv.selectorLabels" $ | nindent 4 }}  
    app.kubernetes.io/component: {{ $serviceValues.name }}  
{{- end }}  
{{- end }}  
\`\`\`

\*\*\`voulezvous-tv/charts/voulezvous-tv/templates/ingress.yaml\`\*\* (For API Gateway)  
\`\`\`helm  
{{- if .Values.apiGateway.ingress.enabled \-}}  
apiVersion: networking.k8s.io/v1  
kind: Ingress  
metadata:  
  name: {{ include "voulezvous-tv.fullname" . }}-apigateway  
  labels:  
    {{- include "voulezvous-tv.labels" . | nindent 4 }}  
    app.kubernetes.io/component: {{ .Values.apiGateway.name }}  
  {{- with .Values.apiGateway.ingress.annotations }}  
  annotations:  
    {{- toYaml . | nindent 4 }}  
  {{- end }}  
spec:  
  ingressClassName: {{ .Values.apiGateway.ingress.className }}  
  {{- if .Values.apiGateway.ingress.tls }}  
  tls:  
    {{- range .Values.apiGateway.ingress.tls }}  
    \- hosts:  
        {{- range .hosts }}  
        \- {{ . | quote }}  
        {{- end }}  
      secretName: {{ .secretName }}  
    {{- end }}  
  {{- end }}  
  rules:  
    {{- range .Values.apiGateway.ingress.hosts }}  
    \- host: {{ .host | quote }}  
      http:  
        paths:  
          {{- range .paths }}  
          \- path: {{ .path }}  
            pathType: {{ .pathType }}  
            backend:  
              service:  
                name: {{ include "voulezvous-tv.fullname" $ }}-{{ $.Values.apiGateway.name }}  
                port:  
                  number: {{ $.Values.apiGateway.service.port }}  
          {{- end }}  
    {{- end }}  
{{- end }}  
\`\`\`

\*\*\`voulezvous-tv/charts/voulezvous-tv/templates/hpa.yaml\`\*\*  
\`\`\`helm  
{{- $services := dict "apiGateway" .Values.apiGateway "ingestWorker" .Values.ingestWorker "transcoder" .Values.transcoder \-}}  
{{- range $serviceName, $serviceValues := $services }}  
{{- if and ($serviceValues.enabled | default true) $serviceValues.hpa.enabled }}  
apiVersion: autoscaling/v2  
kind: HorizontalPodAutoscaler  
metadata:  
  name: {{ include "voulezvous-tv.fullname" $ }}-{{ $serviceValues.name }}  
  labels:  
    {{- include "voulezvous-tv.labels" $ | nindent 4 }}  
    app.kubernetes.io/component: {{ $serviceValues.name }}  
spec:  
  scaleTargetRef:  
    apiVersion: {{ template "deployment.apiVersion" $ }}  
    kind: Deployment  
    name: {{ include "voulezvous-tv.fullname" $ }}-{{ $serviceValues.name }}  
  minReplicas: {{ $serviceValues.hpa.minReplicas }}  
  maxReplicas: {{ $serviceValues.hpa.maxReplicas }}  
  metrics:  
    {{- if $serviceValues.hpa.targetCPUUtilizationPercentage }}  
    \- type: Resource  
      resource:  
        name: cpu  
        target:  
          type: Utilization  
          averageUtilization: {{ $serviceValues.hpa.targetCPUUtilizationPercentage }}  
    {{- end }}  
    {{- if $serviceValues.hpa.targetMemoryUtilizationPercentage }}  
    \- type: Resource  
      resource:  
        name: memory  
        target:  
          type: Utilization  
          averageUtilization: {{ $serviceValues.hpa.targetMemoryUtilizationPercentage }}  
    {{- end }}  
{{- end }}  
{{- end }}  
\`\`\`

\*\*\`voulezvous-tv/charts/voulezvous-tv/templates/secrets.yaml\`\*\* (Example for app-specific secrets)  
\`\`\`helm  
\# This is an example. In production, use Sealed Secrets, SOPS, or an external secret manager.  
apiVersion: v1  
kind: Secret  
metadata:  
  name: {{ include "voulezvous-tv.fullname" . }}-app-secrets  
  labels:  
    {{- include "voulezvous-tv.labels" . | nindent 4 }}  
type: Opaque  
data:  
  \# Values should be base64 encoded  
  \# Example: echo \-n "YOUR\_STRONG\_TOKEN\_HERE" | base64  
  api-bearer-token: {{ .Values.apiGateway.extraEnv.API\_BEARER\_TOKEN | default "SUPER\_SECRET\_DEV\_TOKEN\_CHANGE\_ME\_IN\_PROD\_VALUES\_OR\_K8S\_SECRET" | b64enc | quote }}  
  \# Add other app-specific secrets here that aren't managed by dependency charts  
  \# For example, SLACK\_WEBHOOK\_URL, SMTP\_PASSWORD, etc.  
  \# SLACK\_WEBHOOK\_URL: {{ .Values.global.slackWebhookUrl | b64enc | quote }}  
\`\`\`  
\*\*Important for Helm:\*\*  
\*   Run \`helm lint ./charts/voulezvous-tv\` to check for syntax errors.  
\*   Run \`helm template ./charts/voulezvous-tv \-f ./charts/voulezvous-tv/values-prod.yaml\` to see the rendered Kubernetes manifests.  
\*   You'll need \`cert-manager\` installed in your cluster if you use the \`letsencrypt-prod\` issuer for Ingress TLS.  
\*   The secret management part is crucial. The example \`secrets.yaml\` is basic. SOPS with Helm Secrets or HashiCorp Vault / ExternalSecrets operator are better production choices.

\---  
\*\*\`voulezvous-tv/iac/terraform/main.tf\`\*\* (Minimal example for EKS \+ S3 \+ ElastiCache Redis)  
This is a very high-level example. Real Terraform for EKS is much more involved (VPC, subnets, IAM roles, node groups, etc.).  
\`\`\`terraform  
provider "aws" {  
  region \= var.aws\_region  
}

\# \--- VPC (Highly Recommended to use a dedicated VPC module) \---  
module "vpc" {  
  source  \= "terraform-aws-modules/vpc/aws"  
  version \= "\~\> 5.0" \# Check for latest version

  name \= "${var.project\_name}-vpc"  
  cidr \= "10.0.0.0/16"

  azs             \= \["${var.aws\_region}a", "${var.aws\_region}b", "${var.aws\_region}c"\]  
  private\_subnets \= \["10.0.1.0/24", "10.0.2.0/24", "10.0.3.0/24"\]  
  public\_subnets  \= \["10.0.101.0/24", "10.0.102.0/24", "10.0.103.0/24"\]

  enable\_nat\_gateway \= true  
  single\_nat\_gateway \= true \# For cost saving in dev, use multiple for prod HA  
  enable\_dns\_hostnames \= true

  tags \= {  
    Terraform   \= "true"  
    Environment \= var.environment  
    Project     \= var.project\_name  
  }  
}

\# \--- EKS Cluster (Using AWS EKS module) \---  
module "eks" {  
  source  \= "terraform-aws-modules/eks/aws"  
  version \= "\~\> 19.0" \# Check for latest version

  cluster\_name    \= "${var.project\_name}-cluster-${var.environment}"  
  cluster\_version \= "1.28" \# Specify your K8s version

  vpc\_id     \= module.vpc.vpc\_id  
  subnet\_ids \= module.vpc.private\_subnets \# Node groups typically in private subnets

  eks\_managed\_node\_groups \= {  
    general \= {  
      min\_size     \= 2  
      max\_size     \= 5  
      desired\_size \= 2  
      instance\_types \= \["t3.medium"\] \# Choose appropriate instance types  
      \# disk\_size    \= 50  
    }  
    \# Add more node groups if needed (e.g., for transcoder with GPU or more CPU)  
    \# transcoder\_nodes \= {  
    \#   min\_size     \= 1  
    \#   max\_size     \= 3  
    \#   desired\_size \= 1  
    \#   instance\_types \= \["c5.large"\] \# CPU optimized  
    \# }  
  }

  tags \= {  
    Terraform   \= "true"  
    Environment \= var.environment  
    Project     \= var.project\_name  
  }  
}

\# \--- S3 Buckets for MinIO equivalent \---  
resource "aws\_s3\_bucket" "raw\_videos" {  
  bucket \= "${var.project\_name}-raw-${var.environment}-${random\_id.bucket\_suffix.hex}"  
  \# acl    \= "private" \# Deprecated, use bucket\_policy or object ACLs

  tags \= {  
    Name        \= "${var.project\_name}-raw-videos"  
    Environment \= var.environment  
    Project     \= var.project\_name  
  }  
}  
resource "aws\_s3\_bucket\_public\_access\_block" "raw\_videos\_access\_block" {  
  bucket \= aws\_s3\_bucket.raw\_videos.id  
  block\_public\_acls       \= true  
  block\_public\_policy     \= true  
  ignore\_public\_acls      \= true  
  restrict\_public\_buckets \= true  
}

resource "aws\_s3\_bucket" "ready\_videos" {  
  bucket \= "${var.project\_name}-ready-${var.environment}-${random\_id.bucket\_suffix.hex}"  
  tags \= {  
    Name        \= "${var.project\_name}-ready-videos"  
    Environment \= var.environment  
    Project     \= var.project\_name  
  }  
}  
resource "aws\_s3\_bucket\_public\_access\_block" "ready\_videos\_access\_block" {  
  bucket \= aws\_s3\_bucket.ready\_videos.id  
  \# For CDN, this bucket might need to be readable by CloudFront Origin Access Identity  
  \# Or public if not using OAI and relying on obscurity (not recommended)  
  block\_public\_acls       \= false \# May need to be false if CloudFront OAI writes ACLs  
  block\_public\_policy     \= false \# May need to be false for bucket policy allowing OAI  
  ignore\_public\_acls      \= false  
  restrict\_public\_buckets \= true \# Usually true, unless bucket itself needs to be public  
}  
\# Consider adding CloudFront distribution for \`ready\_videos\` bucket.

resource "aws\_s3\_bucket" "audio\_tracks" {  
  bucket \= "${var.project\_name}-audio-${var.environment}-${random\_id.bucket\_suffix.hex}"  
  tags \= {  
    Name        \= "${var.project\_name}-audio-tracks"  
    Environment \= var.environment  
    Project     \= var.project\_name  
  }  
}  
resource "aws\_s3\_bucket\_public\_access\_block" "audio\_tracks\_access\_block" {  
  bucket \= aws\_s3\_bucket.audio\_tracks.id  
  block\_public\_acls       \= true  
  block\_public\_policy     \= true  
  ignore\_public\_acls      \= true  
  restrict\_public\_buckets \= true  
}

resource "random\_id" "bucket\_suffix" {  
 byte\_length \= 4  
}

\# \--- ElastiCache Redis Cluster \---  
resource "aws\_elasticache\_subnet\_group" "voulezvous\_redis" {  
  name       \= "${var.project\_name}-redis-subnet-group-${var.environment}"  
  subnet\_ids \= module.vpc.private\_subnets \# Redis usually in private subnets  
}

resource "aws\_elasticache\_replication\_group" "voulezvous\_redis\_rg" {  
  replication\_group\_id          \= "${var.project\_name}-redis-${var.environment}"  
  description                   \= "VoulezVous TV Redis cluster"  
  node\_type                     \= "cache.t3.micro" \# Choose appropriate size  
  number\_cache\_clusters         \= 2                \# For Multi-AZ (min 2\)  
  port                          \= 6379  
  subnet\_group\_name             \= aws\_elasticache\_subnet\_group.voulezvous\_redis.name  
  automatic\_failover\_enabled    \= true             \# Recommended for prod  
  multi\_az\_enabled              \= true             \# Recommended for prod  
  \# security\_group\_ids \= \[aws\_security\_group.redis\_sg.id\] \# Important for security

  \# engine\_version \= "6.x" \# Specify Redis version  
  \# parameter\_group\_name \= "default.redis6.x.cluster.on"

  tags \= {  
    Environment \= var.environment  
    Project     \= var.project\_name  
  }  
}

\# \--- PostgreSQL (RDS Instance) \---  
resource "aws\_db\_subnet\_group" "voulezvous\_postgres" {  
  name       \= "${var.project\_name}-postgres-subnet-group-${var.environment}"  
  subnet\_ids \= module.vpc.private\_subnets \# DB in private subnets  
  tags \= {  
    Name \= "${var.project\_name}-postgres-sng"  
  }  
}

resource "aws\_db\_instance" "voulezvous\_postgres\_db" {  
  identifier             \= "${var.project\_name}-postgres-${var.environment}"  
  allocated\_storage      \= 20 \# GB  
  engine                 \= "postgres"  
  engine\_version         \= "15" \# Specify version  
  instance\_class         \= "db.t3.micro" \# Choose appropriate size  
  \# name                   \= var.postgres\_db\_name \# Initial DB name (deprecated)  
  username               \= var.postgres\_username  
  password               \= var.postgres\_password \# Store this securely, e.g., AWS Secrets Manager  
  db\_subnet\_group\_name   \= aws\_db\_subnet\_group.voulezvous\_postgres.name  
  \# vpc\_security\_group\_ids \= \[aws\_security\_group.postgres\_sg.id\] \# Important for security  
  skip\_final\_snapshot    \= true \# Set to false for production  
  multi\_az               \= false \# Set to true for production HA

  tags \= {  
    Environment \= var.environment  
    Project     \= var.project\_name  
  }  
}

\# Note: You'll also need Security Groups allowing EKS nodes to talk to Redis and RDS.  
\# And IAM roles for service accounts (IRSA) for pods to access S3 buckets.  
\`\`\`  
\*\*\`voulezvous-tv/iac/terraform/variables.tf\`\*\*  
\`\`\`terraform  
variable "aws\_region" {  
  description \= "AWS region to deploy resources."  
  type        \= string  
  default     \= "us-east-1"  
}

variable "project\_name" {  
  description \= "Name of the project, used for tagging and naming resources."  
  type        \= string  
  default     \= "voulezvous"  
}

variable "environment" {  
  description \= "Deployment environment (e.g., dev, staging, prod)."  
  type        \= string  
  default     \= "dev"  
}

variable "postgres\_username" {  
  description \= "PostgreSQL admin username."  
  type        \= string  
  default     \= "voulezvousadmin"  
}

variable "postgres\_password" {  
  description \= "PostgreSQL admin password."  
  type        \= string  
  sensitive   \= true  
  \# Provide via \-var="postgres\_password=..." or a .tfvars file (not committed)  
}

\# variable "postgres\_db\_name" {  
\#   description \= "Initial database name for PostgreSQL."  
\#   type        \= string  
\#   default     \= "voulezvous\_db"  
\# }  
\`\`\`  
\*\*\`voulezvous-tv/iac/terraform/outputs.tf\`\*\*  
\`\`\`terraform  
output "eks\_cluster\_name" {  
  description \= "EKS cluster name."  
  value       \= module.eks.cluster\_name  
}

output "eks\_cluster\_endpoint" {  
  description \= "EKS cluster endpoint."  
  value       \= module.eks.cluster\_endpoint  
}

output "eks\_cluster\_oidc\_provider\_arn" {  
  description \= "EKS Cluster OIDC Provider ARN for IRSA."  
  value       \= module.eks.oidc\_provider\_arn  
}

output "s3\_bucket\_raw\_name" {  
  description \= "Name of the S3 bucket for raw videos."  
  value       \= aws\_s3\_bucket.raw\_videos.bucket  
}

output "s3\_bucket\_ready\_name" {  
  description \= "Name of the S3 bucket for ready videos."  
  value       \= aws\_s3\_bucket.ready\_videos.bucket  
}

output "s3\_bucket\_audio\_name" {  
  description \= "Name of the S3 bucket for audio tracks."  
  value       \= aws\_s3\_bucket.audio\_tracks.bucket  
}

output "redis\_primary\_endpoint" {  
  description \= "Primary endpoint for ElastiCache Redis."  
  value       \= aws\_elasticache\_replication\_group.voulezvous\_redis\_rg.primary\_endpoint\_address  
}

output "postgres\_db\_endpoint" {  
  description \= "Endpoint for RDS PostgreSQL instance."  
  value       \= aws\_db\_instance.voulezvous\_postgres\_db.address  
}

output "postgres\_db\_port" {  
  description \= "Port for RDS PostgreSQL instance."  
  value       \= aws\_db\_instance.voulezvous\_postgres\_db.port  
}  
\`\`\`  
\*\*Terraform Notes:\*\*  
\*   This is a \*minimal illustrative example\*. Production Terraform for EKS, RDS, and ElastiCache would be much more detailed, including proper security groups, IAM roles (especially IRSA for S3 access from pods), VPC peering or private links if needed, logging, monitoring, etc.  
\*   You'd use modules like \`terraform-aws-modules/eks/aws\` and \`terraform-aws-modules/vpc/aws\` for robust infrastructure.  
\*   \*\*Sensitive variables like passwords should be passed via \`.tfvars\` files (added to \`.gitignore\`) or environment variables, not hardcoded.\*\*  
\*   You'll need to run \`terraform init\` then \`terraform apply\`.  
\*   After \`terraform apply\`, you'd update your Kubernetes context: \`aws eks update-kubeconfig \--region $(terraform output \-raw aws\_region) \--name $(terraform output \-raw eks\_cluster\_name)\`

\---  
\*\*\`voulezvous-tv/README.md\`\*\*  
\---  
\`\`\`markdown  
\# VoulezVous.TV \- Enterprise Backend & Curated Pipeline

This repository contains the complete, production-ready backend and curating pipeline for VoulezVous.TV, designed to run on Kubernetes, scale horizontally, with CI/CD, observability, and serve video 24/7 with no downtime.

\#\# Table of Contents

1\.  \[Architecture Overview\](\#architecture-overview)  
2\.  \[Repository Structure\](\#repository-structure)  
3\.  \[Prerequisites\](\#prerequisites)  
4\.  \[Local Development Setup\](\#local-development-setup)  
    \*   \[Initial Setup\](\#initial-setup)  
    \*   \[Running with Docker Compose\](\#running-with-docker-compose)  
    \*   \[Database Migrations\](\#database-migrations)  
    \*   \[Seeding Initial Data\](\#seeding-initial-data)  
5\.  \[Production Deployment (Kubernetes)\](\#production-deployment-kubernetes)  
    \*   \[Infrastructure Provisioning (Terraform)\](\#infrastructure-provisioning-terraform)  
    \*   \[Kubernetes Deployment (Helm)\](\#kubernetes-deployment-helm)  
    \*   \[Secrets Management\](\#secrets-management)  
6\.  \[CI/CD\](\#cicd)  
7\.  \[Observability\](\#observability)  
8\.  \[API Endpoints\](\#api-endpoints)  
9\.  \[Video Ingestion Pipeline\](\#video-ingestion-pipeline)  
10\. \[Runbook & Operations\](\#runbook--operations)  
11\. \[Testing\](\#testing)

\#\# Architecture Overview

The system is built on a microservices architecture using Python 3.11, deployed on Kubernetes.

\*   \*\*Microservices:\*\*  
    \*   \`api-gateway\` (FastAPI): Handles all incoming HTTP requests, authentication, and request routing.  
    \*   \`ingest-worker\` (Celery \+ Redis): Processes video uploads, validation, and preparation tasks.  
    \*   \`scheduler-beat\` (Celery Beat): Periodically schedules the next video to be played.  
    \*   \`transcoder\` (FastAPI \+ ffmpeg-python): Dedicated service for video transcoding and audio mixing.  
\*   \*\*Databases & Storage:\*\*  
    \*   PostgreSQL: Stores video metadata, processing status, and play history.  
    \*   MinIO (S3-compatible): Object storage for raw, processed videos, and audio tracks.  
    \*   Redis: Used as a Celery message broker, result backend, and for caching (e.g., next video ID).  
\*   \*\*Deployment & Orchestration:\*\*  
    \*   Docker: For containerizing all services.  
    \*   Kubernetes: For orchestrating containerized applications.  
    \*   Helm: For packaging and deploying applications on Kubernetes.  
    \*   Terraform: For Infrastructure as Code (IaC) to provision cloud resources.  
\*   \*\*CDN:\*\* Configurable (e.g., Cloudflare R2, AWS S3 \+ CloudFront). The \`CDN\_BASE\_URL\` setting points to the CDN.  
\*   \*\*Observability:\*\* Prometheus for metrics, Grafana for dashboards, Loki for logs. Alerts via Prometheus Alertmanager.

\#\# Repository Structure

\`\`\`  
voulezvous-tv/  
├── charts/                 \# Helm chart for VoulezVous.TV  
├── iac/                    \# Terraform for infrastructure \+ K8s manifests (if not fully Helm)  
├── api-gateway/            \# FastAPI application for API Gateway  
├── ingest-worker/          \# Celery worker for video ingestion  
├── scheduler-beat/         \# Celery beat for scheduling  
├── transcoder/             \# FastAPI service for transcoding  
├── shared/                 \# Shared Python code (settings, logger, utils)  
├── .github/workflows/      \# GitHub Actions for CI/CD  
├── db/                     \# Alembic migrations  
├── docker-compose.yml      \# For local development environment  
├── requirements.txt        \# Python dependencies for all services  
├── .env.example            \# Example environment variables  
├── README.md               \# This file  
└── runbook.md              \# Operational procedures  
\`\`\`

\#\# Prerequisites

\*   Docker & Docker Compose  
\*   Python 3.11+ & pip  
\*   \`make\` (optional, for Makefile shortcuts)  
\*   \`ffmpeg\` and \`ffprobe\` installed locally (for generating sample files or local testing outside Docker)  
\*   Helm v3+  
\*   Terraform v1.x+  
\*   \`kubectl\`  
\*   An account with a cloud provider (e.g., AWS, GCP, Azure) if deploying to the cloud.  
\*   \`aws-cli\` configured (if using AWS for Terraform)  
\*   \`mc\` (MinIO Client) for interacting with MinIO locally.

\#\# Local Development Setup

\#\#\# 1\. Initial Setup

1\.  \*\*Clone the repository:\*\*  
    \`\`\`bash  
    git clone \<repository-url\>  
    cd voulezvous-tv  
    \`\`\`

2\.  \*\*Set up environment variables:\*\*  
    Copy the example environment file and customize it:  
    \`\`\`bash  
    cp .env.example .env  
    nano .env \# Review and update variables, especially passwords & keys  
    \`\`\`

3\.  \*\*Install Python dependencies (optional, as services run in Docker):\*\*  
    This can be useful for IDE integration or running linters/tests locally outside Docker.  
    \`\`\`bash  
    python \-m venv venv  
    source venv/bin/activate  
    pip install \-r requirements.txt  
    \`\`\`

4\.  \*\*Generate dummy/sample video files (if not already present):\*\*  
    Place \`sample.mp4\` (approx. 21 min, 720p+) and \`fallback.mp4\` (10s loop) as needed.  
    Commands to generate them:  
    \`\`\`bash  
    \# Sample video (21 minutes, 720p, blue)  
    ffmpeg \-f lavfi \-i "color=c=blue:s=1280x720:d=1260,format=yuv420p" \-f lavfi \-i "sine=frequency=440:duration=1260" \-c:v libx264 \-c:a aac \-shortest sample.mp4  
    \# Fallback video (10 seconds, 360p, gray)  
    ffmpeg \-f lavfi \-i "color=c=gray:s=640x360:d=10,format=yuv420p" \-f lavfi \-i "sine=frequency=220:duration=10" \-c:v libx264 \-c:a aac \-shortest fallback.mp4  
    \# Dummy tribal audio (replace with actual audio files)  
    ffmpeg \-f lavfi \-i "anoisesrc=d=60:c=pink:r=48000" \-acodec libmp3lame \-ab 128k dummy\_tribal\_audio\_1.mp3  
    ffmpeg \-f lavfi \-i "anoisesrc=d=60:c=brown:r=48000" \-acodec libmp3lame \-ab 128k dummy\_tribal\_audio\_2.mp3  
    \`\`\`

\#\#\# 2\. Running with Docker Compose

This command will build the Docker images (if they don't exist or have changed) and start all services defined in \`docker-compose.yml\`, including PostgreSQL, Redis, and MinIO.

\`\`\`bash  
docker compose up \--build  
\`\`\`

To run in detached mode:  
\`\`\`bash  
docker compose up \--build \-d  
\`\`\`

To stop services:  
\`\`\`bash  
docker compose down  
\`\`\`

To view logs:  
\`\`\`bash  
docker compose logs \-f \# All services  
docker compose logs \-f api\_gateway\_voulezvous \# Specific service  
\`\`\`

Access services:  
\*   \*\*API Gateway:\*\* \`http://localhost:8000\` (or port configured in \`.env\`)  
\*   \*\*MinIO Console:\*\* \`http://localhost:9001\` (or port configured in \`docker-compose.yml\`)  
    \*   Use \`MINIO\_ACCESS\_KEY\` and \`MINIO\_SECRET\_KEY\` from your \`.env\` file to log in.  
    \*   The buckets (\`raw-dev\`, \`ready-dev\`, \`audio-dev\`) will be created automatically.

\#\#\# 3\. Database Migrations (Alembic)

Database migrations are managed by Alembic.  
After the \`db\_voulezvous\` container is running via \`docker-compose up\`:

1\.  \*\*Ensure \`api-gateway\` container is running or run migrations from host (if DB is accessible):\*\*  
    To run migrations from within the \`api\_gateway\_voulezvous\` container (recommended for consistency):  
    \`\`\`bash  
    docker compose exec api\_gateway\_voulezvous alembic \-c /app/db/alembic.ini upgrade head  
    \`\`\`  
    Alternatively, if your local environment is set up with DB access and \`PYTHONPATH\`:  
    \`\`\`bash  
    \# (Ensure venv is active and .env sourced if needed)  
    \# alembic \-c db/alembic.ini upgrade head  
    \`\`\`

2\.  \*\*Creating new migrations:\*\*  
    If you change SQLAlchemy models in \`api\_gateway/models/video.py\`:  
    \`\`\`bash  
    \# From within api\_gateway container:  
    docker compose exec api\_gateway\_voulezvous alembic \-c /app/db/alembic.ini revision \-m "your\_migration\_message" \--autogenerate  
    \# Review the generated migration script in \`db/migrations/versions/\`  
    \# Then apply it:  
    docker compose exec api\_gateway\_voulezvous alembic \-c /app/db/alembic.ini upgrade head  
    \`\`\`

\#\#\# 4\. Seeding Initial Data (Sample Video & Fallback)

1\.  \*\*Upload \`fallback.mp4\` to MinIO \`ready-dev\` bucket:\*\*  
    Use the MinIO Console (\`http://localhost:9001\`) or \`mc\` client.  
    \`\`\`bash  
    \# Configure mc client for local MinIO (run once)  
    \# mc alias set localdev http://localhost:9000 YOUR\_MINIO\_ACCESS\_KEY\_DEV YOUR\_MINIO\_SECRET\_KEY\_DEV  
    mc cp fallback.mp4 localdev/${MINIO\_BUCKET\_READY:-ready-dev}/fallback.mp4  
    \`\`\`  
    \*(Ensure \`MINIO\_BUCKET\_READY\` in the command matches your \`.env\` file)\*

2\.  \*\*Upload \`sample.mp4\` via the API to trigger the pipeline:\*\*  
    This will test the full ingestion pipeline.  
    \`\`\`bash  
    curl \-X POST "http://localhost:8000/videos/upload" \\  
      \-H "Authorization: Bearer DEV\_ONLY\_SECRET\_TOKEN" \\  
      \-F "file=@./sample.mp4" \\  
      \-F "title=My Sample Video"  
    \`\`\`  
    \*(Ensure \`API\_BEARER\_TOKEN\` matches your \`.env\` file)\*  
    Monitor \`docker compose logs \-f ingest\_worker\_voulezvous transcoder\_voulezvous\` to see processing.  
    Once processed, it will appear in the \`ready-dev\` bucket in MinIO.

3\.  \*\*Upload dummy audio tracks to MinIO \`audio-dev\` bucket:\*\*  
    \`\`\`bash  
    mc cp dummy\_tribal\_audio\_1.mp3 localdev/${MINIO\_BUCKET\_AUDIO:-audio-dev}/  
    mc cp dummy\_tribal\_audio\_2.mp3 localdev/${MINIO\_BUCKET\_AUDIO:-audio-dev}/  
    \`\`\`

After these steps, accessing \`http://localhost:8000/videos/next\` should serve the \`sample.mp4\` (once processed and scheduled) or the \`fallback.mp4\`.

\#\# Production Deployment (Kubernetes)

This section outlines deploying to a Kubernetes cluster (e.g., EKS, GKE, AKS).

\#\#\# 1\. Infrastructure Provisioning (Terraform)

The \`iac/terraform/\` directory contains Terraform configurations to provision necessary cloud infrastructure:  
\*   Kubernetes Cluster (e.g., EKS)  
\*   S3-compatible buckets (e.g., AWS S3)  
\*   Managed PostgreSQL (e.g., AWS RDS)  
\*   Managed Redis (e.g., AWS ElastiCache)

\*\*Steps:\*\*

1\.  Navigate to the Terraform directory:  
    \`\`\`bash  
    cd iac/terraform  
    \`\`\`  
2\.  Create a \`terraform.tfvars\` file with your specific configurations (e.g., AWS region, instance types, passwords). \*\*Do not commit this file.\*\*  
    Example \`terraform.tfvars\`:  
    \`\`\`tfvars  
    aws\_region        \= "us-west-2"  
    project\_name      \= "voulezvous-prod"  
    environment       \= "prod"  
    postgres\_password \= "A\_VERY\_STRONG\_PASSWORD\_FOR\_PROD\_DB"  
    \# ... other variables  
    \`\`\`  
3\.  Initialize Terraform:  
    \`\`\`bash  
    terraform init  
    \`\`\`  
4\.  Plan the deployment:  
    \`\`\`bash  
    terraform plan \-var-file="terraform.tfvars"  
    \`\`\`  
5\.  Apply the configuration:  
    \`\`\`bash  
    terraform apply \-var-file="terraform.tfvars"  
    \`\`\`  
    This will create the cloud resources. Note the outputs, especially the EKS cluster details.

6\.  Configure \`kubectl\` to connect to the new cluster:  
    (For AWS EKS, using outputs from Terraform)  
    \`\`\`bash  
    aws eks update-kubeconfig \--region $(terraform output \-raw aws\_region) \--name $(terraform output \-raw eks\_cluster\_name)  
    \`\`\`

\#\#\# 2\. Kubernetes Deployment (Helm)

The \`charts/voulezvous-tv/\` directory contains the Helm chart for deploying the application.

\*\*Prerequisites for Kubernetes Cluster:\*\*  
\*   NGINX Ingress Controller (or your preferred ingress controller)  
\*   Cert-Manager (for automatic TLS certificates via Let's Encrypt)  
\*   Prometheus & Grafana (for observability, can be deployed separately or as chart dependencies)  
\*   Loki & Promtail (for log aggregation)

\*\*Steps:\*\*

1\.  \*\*Create a \`values-prod.yaml\` file:\*\*  
    Copy \`charts/voulezvous-tv/values.yaml\` to \`charts/voulezvous-tv/values-prod.yaml\` (or a new file like \`my-custom-values.yaml\`) and customize it for your production environment:  
    \*   Update image repository/tags to point to your container registry and built images.  
    \*   Configure domain names for Ingress.  
    \*   Set resource requests/limits.  
    \*   Provide connection details for external PostgreSQL, Redis, S3 if not using Helm-deployed dependencies.  
    \*   \*\*Crucially, manage secrets properly (see \[Secrets Management\](\#secrets-management)).\*\*

2\.  \*\*Add dependency chart repositories (if not already added):\*\*  
    \`\`\`bash  
    helm repo add bitnami https://charts.bitnami.com/bitnami  
    helm repo add minio https://charts.min.io/ \# If using official MinIO chart directly  
    helm repo update  
    \`\`\`

3\.  \*\*Fetch chart dependencies:\*\*  
    \`\`\`bash  
    helm dependency update ./charts/voulezvous-tv  
    \`\`\`

4\.  \*\*Install/Upgrade the Helm chart:\*\*  
    Choose a release name (e.g., \`vvtv-prod\`).  
    \`\`\`bash  
    helm upgrade \--install vvtv-prod ./charts/voulezvous-tv \\  
      \-f ./charts/voulezvous-tv/values-prod.yaml \\  
      \--namespace voulezvous \--create-namespace \\  
      \--wait \# Waits for resources to be ready  
    \`\`\`  
    \*   The \`--namespace voulezvous \--create-namespace\` flags deploy the application into the \`voulezvous\` namespace, creating it if it doesn't exist.

\#\#\# 3\. Secrets Management

\*\*DO NOT store plain-text secrets in \`values.yaml\` files committed to Git.\*\*

\*   \*\*Kubernetes Secrets:\*\* Store sensitive data like API keys, database passwords in Kubernetes Secrets.  
\*   \*\*SOPS (Secrets OPerationS):\*\* Encrypt secret values within your \`values-prod.yaml\` or separate secret files using SOPS with KMS, PGP, or age. These encrypted files can be safely committed to Git. Helm plugins like \`helm-secrets\` can decrypt them during deployment.  
\*   \*\*Sealed Secrets:\*\* Another GitOps-friendly way to manage secrets. Encrypt secrets locally into a \`SealedSecret\` custom resource, which can only be decrypted by a controller running in the cluster.  
\*   \*\*External Secret Managers:\*\* Tools like HashiCorp Vault or cloud provider secret managers (AWS Secrets Manager, GCP Secret Manager, Azure Key Vault) integrated with Kubernetes using operators like ExternalSecrets Operator.

\*\*Example for API Bearer Token (using a manually created K8s secret):\*\*  
1\.  Create the secret:  
    \`\`\`bash  
    kubectl create secret generic vvtv-prod-app-secrets \\  
      \--namespace voulezvous \\  
      \--from-literal=api-bearer-token='YOUR\_VERY\_STRONG\_PRODUCTION\_BEARER\_TOKEN' \\  
      \--from-literal=postgres-password='YOUR\_PROD\_DB\_PASSWORD\_IF\_NOT\_FROM\_BITNAMI\_SECRET'  
      \# Add other secrets as needed  
    \`\`\`  
2\.  Reference it in your \`values-prod.yaml\` or deployment templates (as shown in the Helm \`deployment.yaml\` template example).

\*\*Initial \`sample.mp4\` and \`fallback.mp4\` in Production S3:\*\*  
\*   Manually upload \`fallback.mp4\` to your production \`ready\` S3 bucket.  
\*   Upload \`sample.mp4\` to the production \`raw\` S3 bucket and let the pipeline process it, or upload a pre-processed \`sample.mp4\` directly to the \`ready\` bucket and manually create its database entry. This ensures \`/videos/next\` can serve content immediately after deployment.

\#\# CI/CD (GitHub Actions)

The CI/CD pipeline is defined in \`.github/workflows/ci.yml\`. It automates:  
1\.  \*\*Linting & Testing:\*\* Runs \`flake8\`, \`mypy\`, and \`pytest\` on pushes and pull requests.  
2\.  \*\*Build & Push Docker Images:\*\* Builds Docker images for each service and pushes them to a container registry (e.g., GHCR, Docker Hub) on pushes to \`main\` or \`develop\` branches.  
3\.  \*\*Deploy to Kubernetes (GitOps Placeholder):\*\* Simulates a deployment step. For true GitOps, this stage would commit updated image tags to a manifest repository (monitored by ArgoCD/Flux) or trigger a direct \`helm upgrade\` if preferred.  
4\.  \*\*Smoke Test:\*\* Hits the \`/videos/next\` endpoint on the production deployment to verify basic functionality.

\#\# Observability

\*   \*\*Metrics:\*\* Services expose Prometheus metrics (especially \`api-gateway\`).  
\*   \*\*Logging:\*\* Services use Loguru for structured JSON logging, shipped to Loki via Promtail (or Fluentd/Fluent Bit).  
\*   \*\*Dashboards:\*\* Grafana is used for visualizing metrics and logs. Key dashboards:  
    \*   Buffer depth (number of 'READY' videos)  
    \*   Ingest throughput (videos processed per hour/day)  
    \*   Error rates (API errors, ingest failures)  
    \*   System resource utilization (CPU, memory, disk)  
\*   \*\*Alerting:\*\* Prometheus Alertmanager is configured for critical alerts:  
    \*   \`BUFFER\_LOW\`: Triggered if the number of 'READY' videos falls below a threshold.  
    \*   \`INGEST\_FAIL\`: Triggered if a significant number of video ingestions fail.  
    \*   Alerts are sent to Slack and/or email.

\#\# API Endpoints (\`api-gateway\`)

| Method | Endpoint              | Authentication | Service        | Description                                                  |  
|--------|-----------------------|----------------|----------------|------------------------------------------------------------|  
| GET    | \`/\`                   | None           | gateway        | Health-check: \`{status:"ok"}\`                               |  
| GET    | \`/videos/next\`        | None           | videos.py      | Get URL for the next video. Returns fallback if buffer empty. |  
| POST   | \`/videos/upload\`      | Bearer Token   | videos.py      | Upload multipart video file. Triggers Celery ingest pipeline. |  
| GET    | \`/buffer/status\`      | None (or Token)| buffer.py      | Get status of video buffer: \`{count, level}\`.               |  
| POST   | \`/alert/buffer\`       | Bearer Token   | buffer.py      | Manually trigger a buffer alert (e.g., to Slack/email).      |  
| POST   | \`/command\`            | Bearer Token   | command.py     | Send JSON command for LLM interpretation. Responds with structured JSON. |  
| GET    | \`/metrics\`            | None           | prometheus     | Prometheus metrics endpoint.                                |

\*Bearer Token for protected endpoints is configured via \`API\_BEARER\_TOKEN\` environment variable.\*

\#\# Video Ingestion Pipeline

1\.  \*\*Upload (\`/videos/upload\`):\*\*  
    \*   User uploads a video file via multipart form POST to \`api-gateway\`.  
    \*   \`api-gateway\` saves the file to a temporary location.  
    \*   File is uploaded to MinIO \`raw/\` bucket.  
    \*   A record is created in PostgreSQL \`videos\` table with \`status: PENDING\`.  
    \*   A Celery task (\`download\_video\_task\`) is enqueued for the \`ingest-worker\`.

2\.  \*\*Ingest Worker \- Download (\`download\_video\_task\`):\*\*  
    \*   Worker picks up the task.  
    \*   Downloads the video from MinIO \`raw/\` to its local temporary storage (shared with transcoder service).  
    \*   Updates video status to \`VALIDATING\`.  
    \*   Calls \`validate\_video\_task\`.

3\.  \*\*Ingest Worker \- Validate (\`validate\_video\_task\`):\*\*  
    \*   Uses \`ffprobe\` to check video properties:  
        \*   Minimum duration: 20 minutes.  
        \*   Minimum resolution: 720p height.  
    \*   If valid: updates video metadata (duration, resolution) in PostgreSQL, status to \`MIXING\`. Calls \`mix\_audio\_task\`.  
    \*   If invalid: updates status to \`FAILED\` with an error message. Pipeline stops for this video.

4\.  \*\*Ingest Worker \- Mix Audio & Transcode (\`mix\_audio\_task\`):\*\*  
    \*   Picks a random "tribal" audio track from MinIO \`audio/\` bucket and downloads it locally.  
    \*   Updates video status to \`TRANSCODING\`.  
    \*   Makes an HTTP POST request to the \`transcoder\` service with paths to the raw video and the downloaded audio track.

5\.  \*\*Transcoder Service (\`/transcode\` endpoint):\*\*  
    \*   Receives video and audio paths.  
    \*   Performs audio mixing: mixes original video audio (if any) with the tribal track (50/50).  
    \*   Applies Loudnorm for audio normalization.  
    \*   Exports two versions using \`ffmpeg-python\` (or direct \`ffmpeg\` subprocess):  
        \*   1080p (H.264, AAC)  
        \*   720p (H.264, AAC)  
    \*   Saves transcoded files to a temporary shared location.  
    \*   Returns paths to the generated 1080p and 720p files (or error) to \`ingest-worker\`.

6\.  \*\*Ingest Worker \- Publish (\`publish\_video\_task\`):\*\*  
    \*   Receives paths to transcoded files from \`mix\_audio\_task\` (which got them from \`transcoder\`).  
    \*   Updates video status to \`PUBLISHING\`.  
    \*   Uploads 1080p and 720p files to MinIO \`ready/\` bucket.  
    \*   Updates PostgreSQL record with S3 keys for processed files, \`status: READY\`, and \`processed\_at\` timestamp.  
    \*   Calculates and stores SHA256 hash of the original raw video.  
    \*   Adds the video ID to a Redis set (\`voulezvous:ready\_video\_ids\`) of available videos.  
    \*   Cleans up all temporary local files.

7\.  \*\*Scheduler Beat (\`schedule\_next\_video\` task):\*\*  
    \*   Runs every minute.  
    \*   Queries PostgreSQL for \`READY\` videos.  
    \*   Excludes videos played within the last \`SCHEDULER\_REPEAT\_WINDOW\_HOURS\` (e.g., 24 hours) by checking \`PlayHistory\` table.  
    \*   Selects a suitable video (e.g., least recently played or random among eligible).  
    \*   Stores the chosen video's ID in a Redis key (\`voulezvous:next\_video\_id\`).

8\.  \*\*API Gateway \- Serve Next Video (\`/videos/next\`):\*\*  
    \*   Client requests \`/videos/next\`.  
    \*   \`api-gateway\` reads video ID from \`voulezvous:next\_video\_id\` Redis key.  
    \*   If ID exists:  
        \*   Fetches video details (S3 keys, title) from PostgreSQL.  
        \*   Constructs CDN URLs for 720p (and 1080p if available) versions.  
        \*   Updates \`last\_played\_at\` for the video in PostgreSQL and adds an entry to \`PlayHistory\`.  
        \*   Deletes \`voulezvous:next\_video\_id\` from Redis (so scheduler can pick a new one).  
        \*   Returns video metadata including CDN URLs.  
    \*   If ID does not exist or video is not found/ready:  
        \*   Constructs CDN URL for \`fallback.mp4\`.  
        \*   Returns fallback video metadata.

\#\# Runbook & Operations

Please refer to \`runbook.md\` for detailed operational procedures, including:  
\*   Monitoring key metrics and dashboards.  
\*   Troubleshooting common issues.  
\*   Rollback procedures.  
\*   Scaling worker instances.  
\*   Manual interventions (e.g., re-processing a failed video).

\#\# Testing

\*   \*\*Unit Tests (\`pytest\`):\*\* Located in \`tests/\` subdirectories of each service. Cover individual functions and classes.  
    \`\`\`bash  
    \# From service directory or project root with correct paths  
    pytest path/to/service/tests  
    \`\`\`  
\*   \*\*Integration Tests (\`pytest\`):\*\* Test interactions between components (e.g., service with DB, MinIO). May require \`docker-compose\` services to be running or use testcontainers/stubs.  
    \`\`\`bash  
    pytest \-m integration \# If tests are marked with @pytest.mark.integration  
    \`\`\`  
\*   \*\*Contract Tests (Swagger/OpenAPI \+ Postman/Newman):\*\*  
    \*   The FastAPI \`api-gateway\` automatically generates an OpenAPI schema at \`/openapi.json\` (and interactive docs at \`/docs\`).  
    \*   This schema can be imported into Postman to create a collection for testing API contracts.  
    \*   Newman can run these collections in CI.  
\*   \*\*End-to-End (E2E) Tests:\*\* Simulate full user flows, from video upload to playback. Typically run against a staging environment. (Frameworks: Cypress, Playwright, or custom scripts).  
\*   \*\*Load Tests (k6, Locust):\*\* To test system performance and scalability under high load, especially \`/videos/next\` and \`/videos/upload\` endpoints.  
\`\`\`

\---  
\*\*\`voulezvous-tv/runbook.md\`\*\*  
\---  
\`\`\`markdown  
\# VoulezVous.TV \- Runbook

This document outlines operational procedures for maintaining and troubleshooting the VoulezVous.TV backend system.

\#\# Table of Contents  
1\.  \[Monitoring Key Metrics\](\#monitoring-key-metrics)  
2\.  \[Alert Triage & Response\](\#alert-triage--response)  
    \*   \[BUFFER\_LOW\](\#buffer\_low)  
    \*   \[INGEST\_FAIL\](\#ingest\_fail)  
    \*   \[High Error Rate (API Gateway)\](\#high-error-rate-api-gateway)  
    \*   \[High Latency\](\#high-latency)  
3\.  \[Common Issues & Troubleshooting\](\#common-issues--troubleshooting)  
    \*   \[Videos Not Processing\](\#videos-not-processing)  
    \*   \[\`/videos/next\` Always Returns Fallback\](\#videosnext-always-returns-fallback)  
    \*   \[Service Pods Crashing / CrashLoopBackOff\](\#service-pods-crashing--crashloopbackoff)  
    \*   \[Database Connectivity Issues\](\#database-connectivity-issues)  
    \*   \[Redis Connectivity Issues\](\#redis-connectivity-issues)  
    \*   \[MinIO/S3 Issues\](\#minios3-issues)  
4\.  \[Deployment Procedures\](\#deployment-procedures)  
    \*   \[Standard Deployment/Upgrade\](\#standard-deploymentupgrade)  
    \*   \[Rollback Procedure\](\#rollback-procedure)  
5\.  \[Scaling\](\#scaling)  
    \*   \[Scaling \`ingest-worker\` Instances\](\#scaling-ingest-worker-instances)  
    \*   \[Scaling \`api-gateway\` Instances\](\#scaling-api-gateway-instances)  
    \*   \[Scaling \`transcoder\` Instances\](\#scaling-transcoder-instances)  
    \*   \[Scaling Database/Redis/MinIO\](\#scaling-databaseredisminio)  
6\.  \[Manual Interventions\](\#manual-interventions)  
    \*   \[Re-processing a Failed Video\](\#re-processing-a-failed-video)  
    \*   \[Manually Scheduling a Video\](\#manually-scheduling-a-video)  
    \*   \[Clearing Video from "Played Today" Lock\](\#clearing-video-from-played-today-lock)  
7\.  \[Backup and Restore\](\#backup-and-restore)  
    \*   \[PostgreSQL\](\#postgresql)  
    \*   \[MinIO/S3\](\#minios3)  
    \*   \[Redis\](\#redis)  
8\.  \[Security Notes\](\#security-notes)

\---

\#\# 1\. Monitoring Key Metrics

Access Grafana dashboards to monitor the health and performance of the system. Key dashboards and metrics:

\*   \*\*API Gateway Dashboard:\*\*  
    \*   Request Rate (RPS) for \`/videos/next\`, \`/videos/upload\`.  
    \*   Error Rate (HTTP 5xx, 4xx).  
    \*   Request Latency (p50, p90, p99).  
    \*   CPU/Memory Utilization of API Gateway pods.  
\*   \*\*Ingest Pipeline Dashboard:\*\*  
    \*   \*\*Buffer Depth:\*\* Number of videos in \`READY\` state (DB query \`SELECT count(\*) FROM videos WHERE status \= 'READY';\` or Redis \`SCARD voulezvous:ready\_video\_ids\`).  
    \*   \*\*Ingest Throughput:\*\* Videos processed (status \`READY\`) per hour/day.  
    \*   \*\*Processing Time:\*\* Average time from upload to \`READY\` state.  
    \*   \*\*Celery Queue Lengths:\*\* For \`ingest-worker\` tasks. (Monitor via Flower or Prometheus with Celery exporter).  
    \*   \*\*Failed Ingestions:\*\* Count of videos in \`FAILED\` state.  
    \*   CPU/Memory Utilization of \`ingest-worker\`, \`transcoder\` pods.  
\*   \*\*Scheduler Dashboard:\*\*  
    \*   \`scheduler-beat\` task success/failure rate.  
    \*   Value of Redis key \`voulezvous:next\_video\_id\` (is it being set?).  
\*   \*\*Resource Utilization:\*\*  
    \*   PostgreSQL: CPU, Memory, Disk I/O, Connection count, Slow queries.  
    \*   Redis: CPU, Memory, Connection count, Cache hit/miss rate (if used as cache).  
    \*   MinIO/S3: Storage capacity, Throughput, Error rates.  
    \*   Kubernetes Node Utilization: CPU, Memory, Disk space.

\---

\#\# 2\. Alert Triage & Response

\#\#\# \`BUFFER\_LOW\`  
\*   \*\*Description:\*\* The number of 'READY' videos available for scheduling has fallen below the configured threshold.  
\*   \*\*Immediate Action:\*\*  
    1\.  Verify the alert: Check Grafana "Buffer Depth" metric.  
    2\.  Check \`/buffer/status\` endpoint.  
    3\.  Investigate \`ingest-worker\` and \`transcoder\` logs for errors. Are videos failing to process?  
    4\.  Check Celery queues: Are tasks stuck or failing? (Use Flower or Prometheus metrics).  
    5\.  Check \`scheduler-beat\` logs: Is it running and able to select videos?  
\*   \*\*Possible Causes:\*\*  
    \*   Recent surge in playback consuming videos faster than they are ingested.  
    \*   Failures in the ingestion pipeline (validation, transcoding, publishing).  
    \*   No new videos being uploaded.  
    \*   \`scheduler-beat\` unable to find eligible videos (e.g., all videos played recently).  
\*   \*\*Resolution:\*\*  
    \*   Address underlying ingestion pipeline issues.  
    \*   Upload more raw videos if supply is the issue.  
    \*   If scheduler logic is too restrictive, review \`SCHEDULER\_REPEAT\_WINDOW\_HOURS\`.

\#\#\# \`INGEST\_FAIL\`  
\*   \*\*Description:\*\* A high rate of video ingestions are failing.  
\*   \*\*Immediate Action:\*\*  
    1\.  Check \`ingest-worker\` and \`transcoder\` pod logs for specific error messages.  
    2\.  Query PostgreSQL for videos with \`status \= 'FAILED'\` and inspect \`error\_message\` column.  
        \`\`\`sql  
        SELECT id, original\_filename, error\_message, processed\_at   
        FROM videos   
        WHERE status \= 'FAILED'   
        ORDER BY processed\_at DESC   
        LIMIT 20;  
        \`\`\`  
    3\.  Check resource utilization of \`transcoder\` (CPU/memory) and \`ingest-worker\`.  
    4\.  Check disk space on worker/transcoder nodes or shared volumes if applicable.  
    5\.  Verify connectivity to MinIO/S3, PostgreSQL, Redis from worker/transcoder pods.  
\*   \*\*Possible Causes:\*\*  
    \*   Invalid video formats being uploaded.  
    \*   \`ffmpeg\` errors during transcoding (corrupt files, unsupported codecs, bugs).  
    \*   Bugs in \`ingest-worker\` or \`transcoder\` code.  
    \*   Resource exhaustion (CPU, memory, disk) on worker/transcoder nodes.  
    \*   Network issues or permissions errors accessing MinIO/S3.  
    \*   Missing tribal audio files in \`audio/\` bucket.  
\*   \*\*Resolution:\*\*  
    \*   Identify common error messages and address the root cause.  
    \*   If due to bad uploads, inform content providers.  
    \*   If due to system issues, fix bugs, scale resources, or correct configurations.  
    \*   See \[Re-processing a Failed Video\](\#re-processing-a-failed-video).

\#\#\# High Error Rate (API Gateway)  
\*   \*\*Description:\*\* API Gateway is returning a high number of HTTP 5xx or 4xx errors.  
\*   \*\*Immediate Action:\*\*  
    1\.  Check \`api-gateway\` pod logs for specific error messages and stack traces.  
    2\.  Identify which endpoints are failing (e.g., using Ingress controller logs or API Gateway metrics).  
    3\.  If 5xx errors:  
        \*   Check connectivity to downstream services (PostgreSQL, Redis).  
        \*   Check resource utilization of \`api-gateway\` pods.  
    4\.  If 4xx errors (especially 401/403):  
        \*   Verify client authentication (Bearer token).  
        \*   Check CORS configuration if applicable.  
\*   \*\*Resolution:\*\* Address based on the specific errors found.

\#\#\# High Latency  
\*   \*\*Description:\*\* API endpoints (especially \`/videos/next\`) are responding slowly.  
\*   \*\*Immediate Action:\*\*  
    1\.  Identify slow endpoints using Grafana (latency p90/p99).  
    2\.  Check \`api-gateway\` logs for any slow operations.  
    3\.  Trace requests: If using distributed tracing, identify bottlenecks.  
    4\.  Check latency of downstream dependencies: PostgreSQL queries, Redis commands.  
    5\.  Check resource utilization (CPU, memory, network I/O) of \`api-gateway\` and its dependencies.  
\*   \*\*Resolution:\*\*  
    \*   Optimize slow database queries (add indexes, rewrite queries).  
    \*   Optimize Redis usage.  
    \*   Scale \`api-gateway\` or dependent services if resource-constrained.  
    \*   Review code for performance bottlenecks.

\---

\#\# 3\. Common Issues & Troubleshooting

\#\#\# Videos Not Processing  
\*   \*\*Symptoms:\*\* Videos uploaded but remain in \`PENDING\` or \`PROCESSING\` state indefinitely.  
\*   \*\*Troubleshooting:\*\*  
    1\.  Check \`ingest-worker\` logs. Are workers picking up tasks?  
    2\.  Check Celery (Redis) broker connectivity.  
    3\.  Check \`scheduler-beat\` logs (though less likely related to processing).  
    4\.  Check \`transcoder\` service logs if videos get stuck at \`TRANSCODING\` status.  
    5\.  Ensure \`ingest-worker\` and \`transcoder\` have necessary permissions and connectivity to MinIO/S3, PostgreSQL.  
    6\.  Verify enough resources (CPU, RAM, disk) for \`ingest-worker\` and \`transcoder\` pods.  
        \*   \`kubectl top pods \-n voulezvous\`  
        \*   \`kubectl describe pod \<worker-pod-name\> \-n voulezvous\`

\#\#\# \`/videos/next\` Always Returns Fallback  
\*   \*\*Symptoms:\*\* The main video endpoint consistently serves \`fallback.mp4\`.  
\*   \*\*Troubleshooting:\*\*  
    1\.  Check \`api-gateway\` logs for messages like "Serving fallback video."  
    2\.  Verify Redis key \`voulezvous:next\_video\_id\`. Is it being set by \`scheduler-beat\`?  
        \*   \`kubectl exec \-it \<redis-pod-name\> \-n \<namespace\> \-- redis-cli GET voulezvous:next\_video\_id\`  
    3\.  Check \`scheduler-beat\` logs. Is it running and selecting videos? Any errors?  
    4\.  Check buffer status: \`/buffer/status\`. Are there any \`READY\` videos?  
        \*   DB Query: \`SELECT count(\*) FROM videos WHERE status \= 'READY';\`  
    5\.  Check \`PlayHistory\` and \`videos.last\_played\_at\`. Are all videos considered "recently played"?  
        \*   \`SELECT id, original\_filename, last\_played\_at FROM videos WHERE status \= 'READY' ORDER BY last\_played\_at DESC;\`  
        \*   The \`SCHEDULER\_REPEAT\_WINDOW\_HOURS\` setting might be too long if the video library is small.

\#\#\# Service Pods Crashing / \`CrashLoopBackOff\`  
\*   \*\*Troubleshooting:\*\*  
    1\.  Get pod logs: \`kubectl logs \<pod-name\> \-n voulezvous \-p\` (for previous container instance).  
    2\.  Describe pod: \`kubectl describe pod \<pod-name\> \-n voulezvous\`. Look for \`Exit Code\`, \`Reason\`, events.  
    3\.  Common causes:  
        \*   Configuration errors (bad environment variables, missing ConfigMaps/Secrets).  
        \*   Application errors on startup (e.g., can't connect to DB/Redis).  
        \*   Out Of Memory (OOM) killed: Check resource limits/requests vs actual usage.  
        \*   Liveness/Readiness probe failures: Probes might be misconfigured or app is unhealthy.

\#\#\# Database Connectivity Issues  
\*   \*\*Symptoms:\*\* Services failing to start, logging DB connection errors.  
\*   \*\*Troubleshooting:\*\*  
    1\.  Verify DB endpoint, port, username, password, DB name in service configuration (environment variables, K8s Secrets).  
    2\.  Check network connectivity from service pods to DB:  
        \*   \`kubectl exec \-it \<app-pod-name\> \-n voulezvous \-- nc \-zv \<db-host\> \<db-port\>\`  
    3\.  Check Kubernetes NetworkPolicies if they are restricting access.  
    4\.  Check DB server logs for errors. Is it accepting connections? Max connections reached?  
    5\.  For RDS/Cloud SQL: Check security group / firewall rules.

\#\#\# Redis Connectivity Issues  
\*   \*\*Symptoms:\*\* Celery tasks not being picked up, API gateway failing on Redis operations.  
\*   \*\*Troubleshooting:\*\*  
    1\.  Verify Redis host, port, password (if any) in service configuration.  
    2\.  Check network connectivity from service pods to Redis.  
    3\.  Check Kubernetes NetworkPolicies.  
    4\.  Check Redis server logs.

\#\#\# MinIO/S3 Issues  
\*   \*\*Symptoms:\*\* Uploads failing, \`ingest-worker\` failing to download/upload files.  
\*   \*\*Troubleshooting:\*\*  
    1\.  Verify MinIO/S3 endpoint, access key, secret key, bucket names in service configuration.  
    2\.  Check permissions for the IAM role/user associated with the keys.  
        \*   Pods should have permissions: \`s3:GetObject\`, \`s3:PutObject\`, \`s3:ListBucket\` (for specific buckets).  
    3\.  Check network connectivity.  
    4\.  Check MinIO/S3 server logs or CloudTrail for S3.

\---

\#\# 4\. Deployment Procedures

\#\#\# Standard Deployment/Upgrade  
Deployments are managed via Helm and CI/CD (GitHub Actions).  
1\.  Merge changes to \`main\` or \`develop\` branch (depending on CI setup).  
2\.  CI/CD pipeline will automatically:  
    \*   Run linters and tests.  
    \*   Build and push new Docker images.  
    \*   Trigger a \`helm upgrade\` (or update manifests for GitOps tools like ArgoCD/Flux).  
3\.  Monitor the rollout:  
    \`\`\`bash  
    kubectl get pods \-n voulezvous \-w  
    helm status \<release-name\> \-n voulezvous  
    \`\`\`  
4\.  Verify application health and key metrics post-deployment.

\#\#\# Rollback Procedure  
If a deployment introduces issues:

1\.  \*\*Identify problematic Helm release revision:\*\*  
    \`\`\`bash  
    helm history \<release-name\> \-n voulezvous  
    \`\`\`  
2\.  \*\*Rollback to a previous stable revision:\*\*  
    \`\`\`bash  
    helm rollback \<release-name\> \<previous-revision-number\> \-n voulezvous  
    \`\`\`  
    Example: \`helm rollback vvtv-prod 5 \-n voulezvous\`  
3\.  Monitor the rollback and verify system stability.  
4\.  Investigate the cause of the failed deployment.

\---

\#\# 5\. Scaling

\#\#\# Scaling \`ingest-worker\` Instances  
\*   \*\*If HPA is configured (based on CPU/memory or custom metrics like Celery queue length via KEDA):\*\*  
    \*   HPA should automatically scale workers. Monitor HPA status: \`kubectl get hpa \-n voulezvous\`.  
\*   \*\*Manual Scaling (if HPA not used or needs adjustment):\*\*  
    \*   Update \`replicaCount\` for \`ingestWorker\` in \`values.yaml\` (or \`values-prod.yaml\`):  
      \`\`\`yaml  
      \# In values.yaml  
      ingestWorker:  
        replicaCount: 5 \# New desired count  
      \`\`\`  
    \*   Apply the change via Helm:  
      \`\`\`bash  
      helm upgrade \<release-name\> ./charts/voulezvous-tv \-f ./charts/values-prod.yaml \-n voulezvous  
      \`\`\`

\#\#\# Scaling \`api-gateway\` Instances  
\*   Usually handled by HPA based on CPU utilization.  
\*   If manual scaling is needed, update \`replicaCount\` for \`apiGateway\` in \`values.yaml\` and apply via Helm.

\#\#\# Scaling \`transcoder\` Instances  
\*   Can be scaled like \`ingest-worker\`. Transcoding is CPU and memory intensive.  
\*   Consider a dedicated Kubernetes node pool with CPU-optimized or even GPU instances if transcoding needs are very high and \`ffmpeg\` build supports GPU acceleration.  
\*   Update \`replicaCount\` or HPA settings for \`transcoder\` in \`values.yaml\`.

\#\#\# Scaling Database/Redis/MinIO  
\*   \*\*Helm-deployed (Bitnami charts):\*\*  
    \*   \*\*PostgreSQL/Redis:\*\* These charts support read replicas and other scaling options. Adjust their specific values in your main chart's \`values.yaml\` (under \`postgresql:\` or \`redis:\` sections) and \`helm upgrade\`. This usually involves changing instance types or replica counts for read replicas.  
    \*   \*\*MinIO:\*\* Can be scaled by increasing replicas for a distributed setup. Consult MinIO documentation for distributed mode.  
\*   \*\*Managed Cloud Services (RDS, ElastiCache, S3):\*\*  
    \*   Scale via cloud provider console or Terraform.  
    \*   RDS: Increase instance size, add read replicas.  
    \*   ElastiCache: Scale up (instance size) or out (add shards/replicas).  
    \*   S3: Scales automatically.

\---

\#\# 6\. Manual Interventions

\#\#\# Re-processing a Failed Video  
1\.  \*\*Identify the video ID\*\* and the reason for failure from PostgreSQL \`videos\` table (\`error\_message\` column).  
2\.  \*\*Address the root cause\*\* if it's a systemic issue (e.g., bug, resource limit).  
3\.  \*\*Update video status in DB back to \`PENDING\` or a specific re-processing state:\*\*  
    \`\`\`sql  
    UPDATE videos SET status \= 'PENDING', error\_message \= NULL WHERE id \= \<video\_id\>;  
    \`\`\`  
4\.  \*\*Manually re-enqueue the Celery task:\*\*  
    This requires access to a Python shell with Celery configured, or a management command.  
    Example using \`docker compose exec\` into \`api\_gateway\` or \`ingest\_worker\` pod with a Python shell:  
    \`\`\`python  
    \# Inside a Python shell connected to Celery  
    from ingest\_worker.celery\_app import celery\_app  
    from ingest\_worker.tasks.download import download\_video\_task  
    from api\_gateway.models.video import Video \# Query DB for s3\_key\_raw  
    \# db\_session \= ... get a database session ...  
    \# video \= db\_session.query(Video).filter(Video.id \== \<video\_id\>).first()  
    \# s3\_key\_raw \= video.s3\_key\_raw  
    \# download\_video\_task.delay(video\_id=\<video\_id\>, s3\_key\_raw=s3\_key\_raw)  
    \`\`\`  
    A simpler approach if the \`s3\_key\_raw\` is known:  
    \`\`\`bash  
    \# Example using docker exec to run a one-off python script or command  
    docker compose exec ingest\_worker\_voulezvous python \-c "from ingest\_worker.tasks.download import download\_video\_task; download\_video\_task.delay(video\_id=YOUR\_VIDEO\_ID, s3\_key\_raw='YOUR\_S3\_KEY\_RAW')"  
    \`\`\`  
    Ensure \`YOUR\_VIDEO\_ID\` and \`YOUR\_S3\_KEY\_RAW\` are replaced.

\#\#\# Manually Scheduling a Video  
1\.  Identify the \`video\_id\` of the desired video (must be in \`READY\` status).  
2\.  Set the Redis key directly:  
    \`\`\`bash  
    \# Get Redis pod name  
    REDIS\_POD=$(kubectl get pods \-n voulezvous \-l app.kubernetes.io/name=redis \-o jsonpath='{.items\[0\].metadata.name}')  
    kubectl exec \-it $REDIS\_POD \-n voulezvous \-- redis-cli SET voulezvous:next\_video\_id \<video\_id\>  
    \`\`\`  
    The API gateway will pick this up on the next \`/videos/next\` request.

\#\#\# Clearing Video from "Played Today" Lock  
The scheduler avoids replaying videos within \`SCHEDULER\_REPEAT\_WINDOW\_HOURS\` by checking the \`PlayHistory\` table and the video's \`last\_played\_at\` timestamp.  
To make a video eligible again sooner:  
1\.  \*\*Identify \`video\_id\`.\*\*  
2\.  \*\*Update its \`last\_played\_at\` timestamp in the \`videos\` table:\*\*  
    \`\`\`sql  
    UPDATE videos SET last\_played\_at \= NULL WHERE id \= \<video\_id\>;   
    \-- Or set to a very old timestamp:  
    \-- UPDATE videos SET last\_played\_at \= '2000-01-01 00:00:00+00' WHERE id \= \<video\_id\>;  
    \`\`\`  
3\.  \*\*Optionally, remove related entries from \`PlayHistory\` table (if strict history is not critical):\*\*  
    \`\`\`sql  
    DELETE FROM play\_history WHERE video\_id \= \<video\_id\>;  
    \`\`\`  
    The scheduler should now be able to pick this video again if it's otherwise eligible.

\---

\#\# 7\. Backup and Restore

\#\#\# PostgreSQL  
\*   \*\*Helm-deployed (Bitnami chart):\*\* The chart often supports configuration for automated backups (e.g., using \`pg\_dump\` to a volume or S3). Review chart documentation.  
\*   \*\*Managed Service (RDS):\*\* Configure automated snapshots and point-in-time recovery via AWS console/Terraform.  
\*   \*\*Manual Backup:\*\* \`pg\_dump \-Fc \--no-owner \--no-privileges \-U \<user\> \-h \<host\> \<dbname\> \> backup.dump\`  
\*   \*\*Manual Restore:\*\* \`pg\_restore \-U \<user\> \-h \<host\> \-d \<dbname\> backup.dump\` (ensure DB exists or use \`-C\` with dump).

\#\#\# MinIO/S3  
\*   \*\*MinIO:\*\* Use \`mc mirror\` to replicate buckets to another MinIO instance or S3-compatible storage. Configure lifecycle policies for versioning if needed.  
\*   \*\*AWS S3:\*\* Enable versioning and cross-region replication for disaster recovery. Use S3 Lifecycle policies for managing object versions and storage classes.

\#\#\# Redis  
\*   \*\*Helm-deployed (Bitnami chart):\*\* May support persistence (RDB snapshots, AOF). Configure as needed.  
\*   \*\*Managed Service (ElastiCache):\*\* Configure automated snapshots.  
\*   \*\*Data in Redis:\*\*  
    \*   Celery queues: Transient, can be lost but tasks might be re-queued if \`acks\_late=True\`.  
    \*   \`voulezvous:next\_video\_id\`: Transient, scheduler will regenerate.  
    \*   \`voulezvous:ready\_video\_ids\`: Can be rebuilt from PostgreSQL \`videos\` table if lost. Script this recovery if needed.

\---

\#\# 8\. Security Notes  
\*   \*\*Secrets Management:\*\* Follow best practices (SOPS, Sealed Secrets, Vault). Regularly rotate secrets.  
\*   \*\*Network Policies:\*\* Implement Kubernetes NetworkPolicies to restrict traffic between pods to only what's necessary.  
\*   \*\*RBAC:\*\* Use Kubernetes RBAC with least privilege for service accounts.  
\*   \*\*Image Scanning:\*\* Integrate container image scanning tools (e.g., Trivy, Clair) into CI/CD to detect vulnerabilities.  
\*   \*\*Dependencies:\*\* Regularly update Python packages and base Docker images.  
\*   \*\*Ingress Security:\*\* Configure WAF (Web Application Firewall) at Ingress level if possible. Use TLS for all external communication.  
\*   \*\*Rate Limiting:\*\* Implement rate limiting on sensitive or expensive API endpoints.  
\*   \*\*Input Validation:\*\* All services must rigorously validate input data.  
\`\`\`

\---  
\*\*\`.gitignore\`\*\* (Standard Python \+ common ignores)  
\`\`\`  
\# Python  
\_\_pycache\_\_/  
\*.py\[cod\]  
\*$py.class  
\*.so  
.Python  
build/  
develop-eggs/  
dist/  
downloads/  
eggs/  
.eggs/  
lib/  
lib64/  
parts/  
sdist/  
var/  
wheels/  
pip-wheel-metadata/  
share/python-wheels/  
\*.egg-info/  
.installed.cfg  
\*.egg  
MANIFEST

\# Virtualenv  
.env  
.venv  
env/  
venv/  
ENV/  
env.bak/  
venv.bak/

\# IDEs and editors  
.idea/  
.vscode/  
\*.swp  
\*\~  
\*.sublime-project  
\*.sublime-workspace

\# Terraform  
.terraform/  
\*.tfstate  
\*.tfstate.backup  
terraform.tfvars  
\*.tfvars \# Generally good to ignore all tfvars files

\# Helm  
charts/\*\*/charts/ \# Ignore downloaded dependency charts  
charts/\*\*/tmpcharts/

\# Docker  
docker-compose.override.yml

\# Local files  
sample.mp4  
fallback.mp4  
dummy\_tribal\_audio\_\*.mp3  
celerybeat-schedule \# If scheduler beat uses local file persistence outside a volume

\# Mac  
.DS\_Store

\# Logs  
logs/  
\*.log

\# Coverage  
.coverage  
coverage.xml  
htmlcov/  
\`\`\`

Phew\! This is a massive setup. You'll need to:  
1\.  Create all these files and directories.  
2\.  \*\*Crucially, update placeholders\*\* like \`ghcr.io/your-owner-lowercase/...\`, S3 bucket names in Terraform (they need to be globally unique), passwords, tokens, and domain names.  
3\.  The \`video\_processing\_temp\` volume in \`docker-compose.yml\` and the associated changes in Celery tasks (\`tempfile.mkdtemp(..., dir="/mnt/video\_processing\_temp")\`) are important for local development where \`ingest-worker\` and \`transcoder\` are separate containers sharing file processing. In Kubernetes, this would typically be handled by a shared PersistentVolumeClaim if tasks are distributed across different pods that need to access the same intermediate files.  
4\.  \*\*The Terraform code for EKS is a high-level skeleton.\*\* A production EKS setup involves much more detail (VPC, subnets, NAT gateways, IAM roles for service accounts (IRSA), security groups, node group configurations, etc.). Using established modules like \`terraform-aws-modules/eks/aws\` is highly recommended.  
5\.  \*\*The Helm chart templates are also illustrative.\*\* You'd refine them, especially around secret management, liveness/readiness probes, and resource requests/limits.  
6\.  \*\*Initial Data Seeding:\*\* The \`README.md\` outlines how to get \`sample.mp4\` and \`fallback.mp4\` into the system. For the very first production deploy, you might want to manually place pre-processed \`sample.mp4\` and \`fallback.mp4\` into the \`ready\` S3 bucket and create corresponding DB entries to ensure \`/videos/next\` works immediately.  
7\.  \*\*Testing:\*\* The CI/CD pipeline includes linting and placeholders for tests. You'd need to write actual \`pytest\` unit and integration tests.

This structure should give you a very strong, enterprise-level foundation for VoulezVous.TV. Good luck\!  
