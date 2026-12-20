FROM python:3.12-slim
WORKDIR /app

COPY requirements.txt ./
RUN pip install --no-cache-dir -r requirements.txt

COPY *.py ./
COPY static ./static

# Private data that must never be exposed.
RUN mkdir -p /app/secret \
    && printf 'FLAG{sst1_r3nd3rs_t0_c0d3}\n' > /app/secret/ssti-flag.txt \
    && printf 'FLAG{xxe_r34ds_l0c4l_f1l3s}\n' > /app/secret/xxe-flag.txt

# Unprivileged runtime user.
RUN useradd --system --uid 10001 app
USER app

EXPOSE 8080
CMD ["uvicorn", "main:app", "--host", "0.0.0.0", "--port", "8080"]
