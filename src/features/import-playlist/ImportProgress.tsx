import type { ImportProgress } from "../../ipc/dto";

export function ImportPanel({ progress }: { progress: ImportProgress | null }) {
  if (!progress) {
    return null;
  }
  const ratio =
    progress.total > 0 ? Math.min(1, progress.completed / progress.total) : 0;
  return (
    <div className="progress">
      {progress.stage !== "completed" && progress.stage !== "failed" ? (
        <div className="scan" />
      ) : null}
      <strong>{label(progress.stage)}</strong>
      <div>
        {progress.total > 0
          ? `${progress.completed}/${progress.total} · 失败 ${progress.failed}`
          : "准备中"}
      </div>
      <div>{progress.message}</div>
      <div
        style={{
          marginTop: "0.7rem",
          height: 2,
          background: "rgba(42,33,24,0.15)",
        }}
      >
        <div
          style={{
            width: `${ratio * 100}%`,
            height: 2,
            background: "#c45c26",
          }}
        />
      </div>
    </div>
  );
}

function label(stage: ImportProgress["stage"]): string {
  switch (stage) {
    case "fetching":
      return "正在获取歌曲";
    case "downloading":
      return "正在下载封面";
    case "processing":
      return "正在生成缓存";
    case "indexing":
      return "正在写入索引";
    case "completed":
      return "导入完成";
    case "failed":
      return "导入失败";
    case "cancelled":
      return "已取消";
  }
}
