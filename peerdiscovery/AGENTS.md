# Peer Discovery Project — Session Memory

## Project Structure
- Workspace: `/Users/tlo/code/rustsandbox/peerdiscovery/`
- Rust crate: `peerdiscovery/` (Cargo.toml, src/main.rs)
- k8s manifests: `k8s/headless-service.yaml`, `k8s/statefulset.yaml`
- Dockerfile: root level

## Architecture
- Rust binary using `hickory-resolver` + `tokio` (current_thread runtime) to SRV-lookup DNS records
- k8s headless service `mesh` in `default` namespace
- StatefulSet `ss`, replicas: 3, labels `app: mesh-node`, `serviceName: mesh`
- SRV records point to pod FQDNs (e.g. `ss-0.mesh.default.svc.cluster.local`)

## DNS Discovery — CRITICAL
- **Query `mesh.default.svc.cluster.local` with SRV** — NOT `_tcp.mesh.default.svc.cluster.local`
- CoreDNS on this cluster returns SRV records at the bare service name (without `_tcp.` prefix)
- `dig SRV mesh.default.svc.cluster.local` returns 3 SRV records pointing to `ss-0`, `ss-1`, `ss-2` pod FQDNs
- Headless service also provides A-records for individual pods
- This was a point of confusion — the `_tcp.` prefix is NOT needed on this cluster's CoreDNS config

## Deployment
- Kind cluster: name `pd`, node `pd-control-plane` (ARM64)
- Dockerfile: multi-stage — `rust:1.88-slim` builder, `debian:bookworm-slim` runtime
- **`kind load docker-image` fails silently** — image loads but doesn't persist on node
- **Fix:** Use `docker save peerdiscovery:latest | docker exec -i pd-control-plane ctr -n k8s.io images import -`
- After image update: `kubectl rollout restart statefulset/ss`
- Check logs: `kubectl logs -f ss-0`

## Docker Build
- Build: `docker buildx build --no-cache -t peerdiscovery:latest .`
- No `--platform` flag needed (native ARM64 build, kind node is ARM64)
- Binary goes to `/usr/local/bin/peerdiscovery`

## Common Commands
```bash
# Build
docker buildx build --no-cache -t peerdiscovery:latest .

# Load into kind (reliable method)
docker save peerdiscovery:latest | docker exec -i pd-control-plane ctr -n k8s.io images import -

# Deploy
kubectl apply -f k8s/
kubectl rollout restart statefulset/ss

# Debug
kubectl get pods -l app=mesh-node
kubectl logs -f ss-0
kubectl describe pod ss-0
docker exec pd-control-plane crictl images | grep peerdiscovery
```

## Troubleshooting Notes
- CrashLoopBackOff with exit code 101 = DNS lookup failed (NXDomain)
- Image pull errors before `kind load` fix: `pull access denied`
- Alpine runtime causes `no such file or directory` (musl vs glibc mismatch)
- Always use `debian:bookworm-slim` for kind node runtime
- Pod container name is `mesh-node` (from StatefulSet spec)
