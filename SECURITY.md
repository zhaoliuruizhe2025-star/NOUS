# Security reporting

Please do not post a vulnerability, exploit details, or sample user data in a public issue. Use GitHub's private vulnerability reporting for this repository if it is enabled. If it is unavailable, contact the repository Owner privately through their GitHub profile to arrange a secure report. No dedicated security email is claimed.

Include the affected version, platform, reproduction steps, and the minimum synthetic data needed. Never include a real NOUS database, Self Model, access token, or model weight. Security reports are reviewed before public disclosure; no response-time or bounty promise is made.

The optional local llama.cpp server listens only on 127.0.0.1 and requires a per-start random API key. NOUS passes a short-lived key-file path rather than a plaintext key in process arguments and removes the file after the owned server exits. This limits accidental process-list disclosure; it does not isolate NOUS from another process running with the same user's privileges. The model and runtime downloads are hash-pinned and require consent. No remote inference endpoint is configured.
