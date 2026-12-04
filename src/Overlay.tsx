import { useEffect, useState, type FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./Overlay.css";

type Challenge = { left: number; right: number };

export default function Overlay() {
  const [challenge, setChallenge] = useState<Challenge | null>(null);
  const [answer, setAnswer] = useState("");
  const [message, setMessage] = useState("");
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    invoke<Challenge>("get_challenge")
      .then(setChallenge)
      .catch((error) => setMessage(`Could not load the challenge: ${error}`));
  }, []);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!/^\d+$/.test(answer) || Number(answer) > 0xffffffff) {
      setMessage("Enter a whole number.");
      return;
    }
    setSubmitting(true);
    try {
      if (!(await invoke<boolean>("answer_challenge", { answer: Number(answer) }))) {
        setMessage("Not quite. Try again.");
        setAnswer("");
      }
    } catch (error) {
      setMessage(`Could not dismiss the alarm: ${error}`);
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <main className="alarm-overlay">
      <form className="challenge" onSubmit={submit}>
        <h1>Alarm</h1>
        {challenge && (
          <>
            <label htmlFor="answer">Solve to dismiss: {challenge.left} + {challenge.right} = ?</label>
            <input id="answer" type="number" min="0" step="1" value={answer}
              onChange={(event) => setAnswer(event.currentTarget.value)} autoFocus required />
            <button type="submit" disabled={submitting}>Dismiss alarm</button>
          </>
        )}
        {message && <p role="alert">{message}</p>}
      </form>
    </main>
  );
}
