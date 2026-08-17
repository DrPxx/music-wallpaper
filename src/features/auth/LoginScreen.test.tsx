import { describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import { LoginScreen } from "./LoginScreen";

vi.mock("../../ipc/commands", () => ({
  api: {
    beginQr: vi.fn().mockResolvedValue({
      challengeId: "challenge",
      qrSvg: "<svg xmlns='http://www.w3.org/2000/svg'></svg>",
      expiresAt: "2099-01-01T00:00:00Z",
    }),
    pollQr: vi.fn().mockResolvedValue({
      phase: "waitingScan",
      user: null,
      hint: "打开网易云音乐 App，扫描二维码",
    }),
    cancelQr: vi.fn().mockResolvedValue(undefined),
    startDemo: vi.fn(),
  },
  AppError: class AppError extends Error {
    dto = {
      code: "internal",
      message: "",
      nextAction: "",
      dataKept: "",
    };
  },
}));

describe("login copy", () => {
  it("renders brand and privacy promise without password fields", async () => {
    render(<LoginScreen onAuthenticated={() => undefined} />);
    expect(screen.getByText("辑")).toBeInTheDocument();
    expect(screen.getByText("墙")).toBeInTheDocument();
    expect(document.querySelector("input[type=password]")).toBeNull();
    expect(screen.getByText(/系统凭据存储/)).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.getByText("打开网易云音乐 App，扫描二维码")).toBeInTheDocument(),
    );
  });
});
