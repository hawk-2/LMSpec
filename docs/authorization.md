# Per-request authorization

For every RPC, including each page, send exactly one `authorization` metadata value. Use the literal prefix `LMSpec ` followed by the unpadded base64url encoding of the binary `lmspec.common.v1.AuthorizationPackage`. The complete value is limited to 6144 bytes. Base64 is encoding only. Use authenticated TLS off loopback.

The client selects a trusted endpoint, supplies its configured instance ID and includes one short-lived Blackbaud session or Google access token. The client retains refresh credentials and renews access when required. Fixture subjects are restricted to synthetic adapters.

Adapters must reject missing, duplicate, malformed, wrong-instance or wrong-provider credentials on live calls. Never derive an upstream URL from the package. The upstream determines identity and authorization. Isolate cookies, caches and pagination between principals, even on multiplexed channels. A credential change can invalidate page tokens. Restart pagination after renewal.

Do not log, persist or echo packages. An application forwarding a package must authenticate its own caller separately, restrict the destination and operation, and discard the package after the request. Never pass it to a model.
