import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import "./App.css";

function App() {
  const [url, setUrl] = useState("");
  const [alarmTime, setAlarmTime] = useState("08:00");
  const [status, setStatus] = useState("");

  async function saveUrl() {
    try {
      await invoke("save_url", { url });
      setStatus("URL saved!");
      setTimeout(() => setStatus(""), 2000);
    } catch (error) {
      setStatus(`Error: ${error}`);
    }
  }

  async function saveAlarmTime() {
    try {
      const [hours, minutes] = alarmTime.split(":").map(Number);
      await invoke("save_alarm_time", { hours, minutes });
      setStatus("Alarm time saved!");
      setTimeout(() => setStatus(""), 2000);
    } catch (error) {
      setStatus(`Error: ${error}`);
    }
  }

  async function getUrl() {
    const url = await invoke("get_url");
    if (!url) {
      return "";
    }
    return url as string;
  }

  async function getAlarmTime() {
    const time = await invoke("get_alarm_time");
    if (time) {
      return time as string;
    }
    return "08:00";
  }

  async function showUrl() {
    if (url) {
      await openUrl(url);
    }
  }

  useEffect(() => {
    getUrl().then(setUrl);
    getAlarmTime().then(setAlarmTime);
  }, []);

  return (
    <main className="container">
      <h1>Alarm Settings</h1>
      
      <section className="settings-section">
        <label htmlFor="url-input">Alarm URL:</label>
        <input
          id="url-input"
          value={url}
          onChange={(e) => setUrl(e.currentTarget.value)}
          placeholder="Enter a URL (http:// or https://)"
          type="url"
        />
        <button onClick={saveUrl}>Save URL</button>
        <button onClick={showUrl}>Open URL Now</button>
      </section>

      <section className="settings-section">
        <label htmlFor="time-input">Alarm Time (24-hour format):</label>
        <input
          id="time-input"
          value={alarmTime}
          onChange={(e) => setAlarmTime(e.currentTarget.value)}
          type="time"
        />
        <button onClick={saveAlarmTime}>Save Alarm Time</button>
      </section>

      {status && <p className="status">{status}</p>}
    </main>
  );
}

export default App;
