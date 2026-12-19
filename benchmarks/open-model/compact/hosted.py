"""Single-turn, text-only HTTPS adapters for the manual compact benchmark."""
import http.client
import json
import re

LIMIT = 64 * 1024


def require(ok):
    if not ok:
        raise ValueError()


def unique(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs))
    return obj


def request(provider, model, key, messages, max_tokens):
    require(type(max_tokens) is int and 64 <= max_tokens <= 4096)
    require(isinstance(model, str) and len(model) <= 128 and
            re.fullmatch(r"[a-zA-Z0-9][\w-]*(?:\.[\w-]+)*", model, re.ASCII))
    require(isinstance(key, str) and re.fullmatch(r"[\w.-]{1,1024}", key, re.ASCII))
    require(isinstance(messages, list) and len(messages) == 2)
    for msg, role in zip(messages, ("system", "user"), strict=True):
        require(isinstance(msg, dict) and set(msg) == {"role", "content"} and
                msg["role"] == role and isinstance(msg["content"], str) and msg["content"].strip())
    system, user = (msg["content"] for msg in messages)
    headers = {"Content-Type": "application/json", "Accept-Encoding": "identity"}
    if provider == "openai":
        host, path = "api.openai.com", "/v1/responses"
        headers["Authorization"] = "Bearer " + key
        payload = dict(model=model, instructions=system, input=user, store=False, max_output_tokens=max_tokens)
    elif provider == "anthropic":
        host, path = "api.anthropic.com", "/v1/messages"
        headers.update({"x-api-key": key, "anthropic-version": "2023-06-01"})
        payload = dict(model=model, system=system, messages=[messages[1]], max_tokens=max_tokens)
    elif provider == "gemini":
        host, path = "generativelanguage.googleapis.com", f"/v1beta/models/{model}:generateContent"
        headers["x-goog-api-key"] = key
        payload = dict(systemInstruction={"parts": [{"text": system}]},
                       contents=[{"role": "user", "parts": [{"text": user}]}],
                       generationConfig={"maxOutputTokens": max_tokens})
    else:
        raise ValueError()
    body = json.dumps(payload, ensure_ascii=False).encode()
    require(len(body) <= LIMIT and key.encode() not in body and key not in host + path)
    return host, path, headers, body


def post(host, path, headers, body):
    # HTTPSConnection neither follows redirects nor retries a failed POST.
    conn = http.client.HTTPSConnection(host, timeout=60)
    try:
        conn.request("POST", path, body, headers)
        response = conn.getresponse()
        require(response.status == 200)
        raw = response.read(LIMIT + 1)
        require(len(raw) <= LIMIT)
        return json.loads(raw.decode(), object_pairs_hook=unique)
    finally:
        conn.close()


def tokens(n):
    require(type(n) is int and n >= 0)
    return n


def no_tools(obj):
    require(obj.get("tool_calls") in (None, []) and obj.get("function_call") is None)


def result(finish, parts, prompt, completion, reasoning=None):
    require(len(parts) <= 1 and all(isinstance(s, str) for s in parts))
    if finish == "stop":
        require(len(parts) == 1 and parts[0].encode())
    row = dict(text=parts[0] if finish == "stop" else "", finish=finish,
               prompt_tokens=tokens(prompt), completion_tokens=tokens(completion))
    if reasoning is not None:
        require(tokens(reasoning) <= completion)
        row["reasoning_tokens"] = reasoning
    return row


def openai(data):
    if data["status"] == "incomplete":
        finish = {"max_output_tokens": "length", "content_filter": "blocked"}[data["incomplete_details"]["reason"]]
    else:
        require(data["status"] == "completed" and not data.get("incomplete_details"))
        finish = "stop"
    require(isinstance(data["output"], list))
    messages = []
    for item in data["output"]:
        no_tools(item)
        if item["type"] == "reasoning":
            require(item.get("status") in (None, "completed", data["status"]))
        else:
            require(item["type"] == "message" and item["role"] == "assistant" and
                    item["status"] in ("completed", data["status"]))
            messages.append(item)
    parts = []
    if messages:
        message, = messages
        if message.get("refusal"):
            finish = "blocked"
        content = message["content"]
        require(isinstance(content, list))
        if content:
            part, = content
            if part["type"] == "refusal":
                finish = "blocked"
            else:
                require(part["type"] == "output_text")
                parts.append(part["text"])
    usage = data["usage"]
    return result(finish, parts, usage["input_tokens"], usage["output_tokens"],
                  usage.get("output_tokens_details", {}).get("reasoning_tokens"))


def anthropic(data):
    require(data["type"] == "message" and data["role"] == "assistant" and isinstance(data["content"], list))
    finish = {"end_turn": "stop", "max_tokens": "length", "model_context_window_exceeded": "length",
              "refusal": "blocked"}[data["stop_reason"]]
    parts = []
    for part in data["content"]:
        if part["type"] == "thinking":
            require(isinstance(part["thinking"], str))
        elif part["type"] == "redacted_thinking":
            require(isinstance(part["data"], str))
        else:
            require(part["type"] == "text")
            parts.append(part["text"])
    usage = data["usage"]
    prompt = (tokens(usage["input_tokens"]) + tokens(usage.get("cache_read_input_tokens", 0)) +
              tokens(usage.get("cache_creation_input_tokens", 0)))
    return result(finish, parts, prompt, usage["output_tokens"])


def gemini(data):
    candidates = data.get("candidates", [])
    require(isinstance(candidates, list))
    parts = []
    if data.get("promptFeedback", {}).get("blockReason"):
        require(not candidates)
        finish = "blocked"
    else:
        candidate, = candidates
        reason = candidate["finishReason"]
        if reason in ("SAFETY", "RECITATION", "LANGUAGE", "BLOCKLIST", "PROHIBITED_CONTENT", "SPII"):
            finish = "blocked"
        else:
            finish = {"STOP": "stop", "MAX_TOKENS": "length"}[reason]
        content = candidate.get("content", {})
        items = content.get("parts", [])
        require(isinstance(items, list) and (not items or content["role"] == "model"))
        for item in items:
            require(set(item) <= {"text", "thought", "thoughtSignature"} and
                    isinstance(item["text"], str) and type(item.get("thought", False)) is bool)
            if not item.get("thought"):
                parts.append(item["text"])
    usage = data["usageMetadata"]
    # Gemini lists thoughts separately. OpenAI and Anthropic include them in output_tokens.
    thinking = usage.get("thoughtsTokenCount")
    visible = usage["candidatesTokenCount"] if finish == "stop" else usage.get("candidatesTokenCount", 0)
    return result(finish, parts, usage["promptTokenCount"],
                  tokens(visible) + tokens(usage.get("thoughtsTokenCount", 0)), thinking)


def ask(provider, model, key, messages, max_tokens):
    """Return one final answer and usage. Never expose provider diagnostics or partial answers."""
    try:
        args = request(provider, model, key, messages, max_tokens)
    except Exception:
        raise ValueError("Invalid hosted benchmark request") from None
    try:
        data = post(*args)
        no_tools(data)
        require(data.get("error") is None and not data.get("refusal"))
        row = {"openai": openai, "anthropic": anthropic, "gemini": gemini}[provider](data)
        require(key not in row["text"])
        return row
    except Exception:
        # Keep response bodies, request headers and transport errors out of the exception chain.
        pass
    raise RuntimeError("Hosted benchmark request failed or returned an invalid reply")
