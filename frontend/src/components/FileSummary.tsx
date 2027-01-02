import './handoff.css';

export type FileDetails = Pick<File, 'name' | 'size'>;

export function formatGB(bytes: number) {
  return (bytes / 1_000_000_000).toFixed(1) + ' GB';
}

function fileSize(bytes: number) {
  if (bytes >= 1_000_000_000) return formatGB(bytes);
  if (bytes >= 1_000_000) return Number((bytes / 1_000_000).toFixed(1)) + ' MB';
  if (bytes >= 1000) return Number((bytes / 1000).toFixed(1)) + ' kB';
  return bytes === 1 ? '1 byte' : bytes + ' bytes';
}

export function FileIcon() {
  return <svg className="ml-file-icon" aria-hidden="true" viewBox="0 0 32 32" fill="none"
    stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <path d="M18 3H7a2 2 0 0 0-2 2v22a2 2 0 0 0 2 2h18a2 2 0 0 0 2-2V12L18 3Zm0 0v9h9M11 18h10m-10 5h6" />
  </svg>;
}

interface FileSummaryProps {
  file: FileDetails;
  /** Omit for recipients. A null sender estimate means timing is unavailable. */
  estimate?: string | null;
}

export function FileSummary({ file, estimate }: FileSummaryProps) {
  return <span className="ml-file">
    <FileIcon />
    <span>
      <bdi>{file.name}</bdi>
      <span>{fileSize(file.size)}</span>
      {estimate !== undefined && <span>{estimate ?? 'No estimate available'}</span>}
    </span>
  </span>;
}
