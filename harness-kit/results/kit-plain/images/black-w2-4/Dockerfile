# kitplain-black:1 (written 11 Dec 2026, not built). Python 3.7 and the pinned packages of requirements.txt; no source.
FROM python:3.7-slim@sha256:ffd28e36ef37b3a4a24f6a771a48d7c5499ea42d6309ac911a3f699e122060be
COPY requirements.txt /tmp/requirements.txt
RUN pip install --no-cache-dir --no-deps -r /tmp/requirements.txt && rm /tmp/requirements.txt && pip check
ENV PYTHONPATH=/t PIP_NO_INDEX=1 PYTHONDONTWRITEBYTECODE=1
WORKDIR /t
