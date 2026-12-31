import { useId, useLayoutEffect, useRef, type ReactNode, type RefObject } from 'react';
import { Button } from './Button';
import { Panel } from './Panel';
import { Alert } from './Alert';
import './Dialog.css';

interface DialogProps {
  open: boolean;
  title: string;
  children: ReactNode;
  dismissLabel: string;
  confirmLabel: string;
  onDismiss: () => void;
  onConfirm: () => void;
  destructive?: boolean;
  pendingMessage?: string;
  error?: string;
  fallbackFocus?: RefObject<HTMLElement | null>;
}

export function Dialog({
  open, title, children, dismissLabel, confirmLabel, onDismiss, onConfirm,
  destructive, pendingMessage, error, fallbackFocus,
}: DialogProps) {
  const element = useRef<HTMLDialogElement>(null);
  const safeAction = useRef<HTMLButtonElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const titleId = useId();
  const pending = Boolean(pendingMessage);

  useLayoutEffect(() => {
    const dialog = element.current;
    if (!open || !dialog) return;
    const trigger = document.activeElement;
    dialog.showModal();
    return () => {
      dialog.close();
      if (trigger instanceof HTMLElement && trigger.isConnected && trigger !== document.body) {
        trigger.focus();
      } else {
        fallbackFocus?.current?.focus();
      }
    };
  }, [open, fallbackFocus]);

  useLayoutEffect(() => {
    if (!open) return;
    const dialog = element.current;
    if (!dialog) return;
    if (pending) dialog.focus();
    else if (dialog.scrollHeight > dialog.clientHeight) {
      heading.current?.focus();
      dialog.scrollTop = 0;
    } else safeAction.current?.focus();
  }, [open, pending]);

  return (
    <dialog
      className="ml-dialog"
      ref={element}
      aria-labelledby={titleId}
      onCancel={event => {
        event.preventDefault();
        if (!pending) onDismiss();
      }}
      onKeyDown={event => {
        if (event.key === 'Escape') {
          event.preventDefault();
          if (!pending) onDismiss();
          return;
        }
        if (event.key !== 'Tab') return;
        const items = Array.from(event.currentTarget.querySelectorAll<HTMLElement>(
          'button:enabled, input:enabled, select:enabled, textarea:enabled, a[href], [tabindex="0"]'
        )).filter(item => item.tabIndex >= 0 && item.getClientRects().length > 0);
        const first = items[0];
        const last = items.at(-1);
        if (!first || !last) {
          event.preventDefault();
        } else if (event.target === heading.current || event.target === (event.shiftKey ? first : last)) {
          event.preventDefault();
          (event.shiftKey ? last : first).focus();
        }
      }}
    >
      <Panel>
        <h2 ref={heading} tabIndex={-1} id={titleId}>{title}</h2>
        {children}
        {error && <Alert tone="error" announce="urgent">{error}</Alert>}
        {pending && <p role="status">{pendingMessage}</p>}
        <div className="ml-dialog__actions">
          <Button ref={safeAction} variant="secondary" disabled={pending} onClick={onDismiss}>
            {dismissLabel}
          </Button>
          <Button variant={destructive ? 'confirm' : 'primary'} pending={pending} onClick={onConfirm}>
            {confirmLabel}
          </Button>
        </div>
      </Panel>
    </dialog>
  );
}
