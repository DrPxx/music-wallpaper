import { useEffect, useMemo, useRef, useState } from "react";
import { api, AppError } from "../../ipc/commands";
import type { AuthStatus, QrLoginChallenge, QrLoginStatus } from "../../ipc/dto";

interface Props {
  onAuthenticated: (status: AuthStatus) => void;
}

export function LoginScreen({ onAuthenticated }: Props) {
  const [challenge, setChallenge] = useState<QrLoginChallenge | null>(null);
  const [status, setStatus] = useState<QrLoginStatus | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [busy, setBusy] = useState(false);
  const challengeRef = useRef<QrLoginChallenge | null>(null);
  const requestGeneration = useRef(0);
  const mounted = useRef(true);

  async function refresh() {
    const generation = ++requestGeneration.current;
    const previous = challengeRef.current;
    challengeRef.current = null;
    if (previous) {
      void api.cancelQr(previous.challengeId).catch(() => undefined);
    }
    setBusy(true);
    setError(null);
    try {
      const next = await api.beginQr();
      if (!mounted.current || generation !== requestGeneration.current) {
        void api.cancelQr(next.challengeId).catch(() => undefined);
        return;
      }
      challengeRef.current = next;
      setChallenge(next);
      setStatus({
        phase: "waitingScan",
        user: null,
        hint: "打开网易云音乐 App，扫描二维码",
      });
    } catch (err) {
      if (mounted.current && generation === requestGeneration.current) {
        setError(err as AppError);
      }
    } finally {
      if (mounted.current && generation === requestGeneration.current) {
        setBusy(false);
      }
    }
  }

  useEffect(() => {
    mounted.current = true;
    void refresh();
    return () => {
      mounted.current = false;
      requestGeneration.current += 1;
    };
  }, []);

  const phaseRef = useRef(status?.phase);

  useEffect(() => {
    phaseRef.current = status?.phase;
  }, [status]);

  useEffect(() => {
    if (!challenge) {
      return;
    }
    let disposed = false;
    let polling = false;
    const timer = window.setInterval(async () => {
      if (disposed || polling) {
        return;
      }
      const phase = phaseRef.current;
      if (phase === "confirmed" || phase === "expired" || phase === "cancelled") {
        return;
      }
      polling = true;
      try {
        const next = await api.pollQr(challenge.challengeId);
        if (disposed || challengeRef.current?.challengeId !== challenge.challengeId) {
          return;
        }
        setStatus(next);
        if (next.phase === "confirmed" && next.user) {
          onAuthenticated({
            state: "authenticated",
            user: next.user,
            sessionValid: true,
          });
        }
      } catch (err) {
        if (disposed || challengeRef.current?.challengeId !== challenge.challengeId) {
          return;
        }
        const appErr = err as AppError;
        setError(appErr);
        if (appErr.dto.code === "qrExpired") {
          setStatus({ phase: "expired", user: null, hint: "二维码已过期，请刷新" });
        }
      } finally {
        polling = false;
      }
    }, 3000);
    return () => {
      disposed = true;
      window.clearInterval(timer);
    };
  }, [challenge, onAuthenticated]);

  const title = useMemo(() => {
    if (status?.phase === "waitingConfirm") {
      return "请在手机上确认";
    }
    if (status?.phase === "expired") {
      return "二维码已过期";
    }
    return "用网易云扫码登录";
  }, [status]);

  return (
    <section className="poster">
      <div className="brand-col">
        <div>
          <div className="brand-mark">
            <span>辑</span>
            <span>墙</span>
          </div>
          <p className="tagline">把你的歌单铺成一面会走动的桌面。封面潮水一样横过主屏。</p>
        </div>
        <p className="privacy">
          登录凭据只留在这台电脑的系统凭据存储里，歌单和封面缓存在本地。我们没有服务器可上传。
        </p>
      </div>
      <div className="stage">
        <div>
          <div className="vinyl" aria-hidden="true">
            <div className="qr-plate">
              {challenge ? (
                <div dangerouslySetInnerHTML={{ __html: challenge.qrSvg }} />
              ) : (
                <div style={{ aspectRatio: "1", background: "#ead9b8" }} />
              )}
            </div>
          </div>
          <div className="hint">
            <strong>{title}</strong>
            <span>{status?.hint ?? (busy ? "正在申请二维码…" : "")}</span>
          </div>
          <div className="actions">
            <button className="primary" onClick={() => void refresh()} disabled={busy}>
              刷新二维码
            </button>
            <button
              className="linkish"
              onClick={async () => {
                const demo = await api.startDemo();
                onAuthenticated(demo);
              }}
            >
              先看演示歌单
            </button>
          </div>
          {error ? (
            <div className="error-box">
              <div>{error.dto.message}</div>
              <div>{error.dto.nextAction}</div>
              <div>{error.dto.dataKept}</div>
            </div>
          ) : null}
        </div>
      </div>
    </section>
  );
}
