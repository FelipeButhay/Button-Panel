import { open } from "@tauri-apps/plugin-dialog";
import "./css/New.css"
import { useEffect, useRef, useState } from "react";
import { readFile } from "@tauri-apps/plugin-fs";

// import { convertFileSrc } from "@tauri-apps/api/core";
import { Howl } from "howler";
import { invoke } from "@tauri-apps/api/core";

function clamp(a, min, max) {
    if (a < min) return min;
    if (a > max) return max;
    return a;
}

function Wave({ cuts, waveData, playing, soundLength, trackPos  }) {
    return <>
        <div className="playing-bar"
            key={playing ? "playing" : "stopped"}
            style={{
                animation: 
                    `playing-bar-move 
                    linear infinite
                    ${soundLength}s
                    ${playing ? "running" : "paused"}
                    ${playing ? -cuts[0]*soundLength : soundLength}s`,
                opacity: playing ? 1 : 0,
            }}
        ></div>
        <span className="track-time">{trackPos + "s" + " - " + (soundLength ?? "?") + "s"}</span>
        <svg viewBox="-40 -10 80 20">
            <defs>
                <mask id="mask-a" mask-type="luminance">
                    {
                        (cuts == undefined || cuts[1] == undefined || cuts[1] == undefined) ?
                        (
                            <rect fill="#fff" y="-10" height="20"
                               width="80" x="-40"/>
                        ) : (
                            <rect fill="#fff" y="-10" height="20"
                                width={72 * (cuts[1] - cuts[0])} 
                                x={72 * cuts[0] - 36}/>
                        )
                    }
                </mask>
                <g id="wave">
                    {
                        waveData.map((v, i) => {
                            return <path strokeWidth="1.4" 
                                strokeLinecap="round"
                                d={`M ${i*2 - 35} -${v*5} V ${v*5}`}
                            />
                        })
                    }
                </g>
            </defs>
            <use stroke="var(--bg-xlight)" href="#wave"/>
            <use stroke="var(--text)" href="#wave" mask="url(#mask-a)"/>
        </svg>
    </>
}

// type = a, = i 
async function copyFile(name, extensions, type) {
    const filePath = await open({
        multiple: false,
        filters: [
            { name: name, extensions: extensions }
        ]
    });

    const file = filePath.split("\\").at(-1);

    const new_file = await invoke("copy_file_to_temp", {src: filePath, fileName: file})
    return new_file;
}

const ICON_EXTENSIONS = ["jpeg", "jpg", "png", "ico", "svg"];
const SOUND_EXTENSIONS = ["mp3", "wav", "ogg", "mp4", "mov", "mkv"];

export default function New({toPanel}) {
    const [iconSrc, setIconSrc] = useState(undefined); //
    const [soundSrc, setSoundSrc] = useState(undefined); //
    const [soundWave, setSoundWave] = useState([]);
    const title = useRef(""); //

    const [isPlaying, setIsPlaying] = useState(false);
    const sound = useRef(undefined);
    const [cuts, setCuts] = useState([0, 1]); //

    const [soundLength, setSoundLength] = useState(undefined);
    const [trackPos, setTrackPos] = useState(0);

    const [volume, setVolume] = useState(1); //

    const [response, setResponse] = useState(undefined);

    useEffect(() => {
        if (soundSrc != undefined) {
            async function asyncGetSound() {
                const data = await readFile(soundSrc);

                const blob = new Blob([data], { type: 'audio/wav' });
                const soundUrl = URL.createObjectURL(blob);
                // const soundUrl = convertFileSrc(soundSrc);

                sound.current = await new Howl({
                    src: [soundUrl],
                    html5: true,
                    volume: volume * volume * volume,
                    onplay: () => setIsPlaying(true),
                    onpause: () => setIsPlaying(false),
                    onstop: () => setIsPlaying(false),
                    onend: () => setIsPlaying(false),
                    onload: () => {
                        const dur = sound.current.duration();
                        setSoundLength(dur.toFixed(2));
                    },
                });

                sound.current.play();
                sound.current.stop();
            }
            asyncGetSound();

            async function asyncGetWave () {
                let wave = await invoke("generate_waveform", {path: soundSrc, samples: 35});
                const max = Math.max(...wave.map(v => Math.abs(v)));
                console.log(max);
                wave = wave.map((v) => Math.abs(v) / max);

                console.log(wave);
                setSoundWave(wave);
            } 
            asyncGetWave();
        }
    }, [soundSrc]);

    useEffect(() => {
        let interval;
        if (isPlaying && sound.current) {
            interval = setInterval(() => {
                const pos = sound.current.seek();
                setTrackPos(pos.toFixed(2));
            }, 50);
        } else {
            clearInterval(interval);
            setTrackPos(0);
        }
        return () => clearInterval(interval);
    }, [isPlaying]);


    function handleSlider(e) {
        if (sound.current) {
            const newVolume = e.target.value / 1000.;

            sound.current.volume(newVolume * newVolume * newVolume);
            setVolume(newVolume);
            e.target.style.setProperty("--volume", `${newVolume * 100}%`);
        }
    }

    async function handleCancel() {
        if (sound.current != undefined) sound.current.stop();
        invoke("clear_temp");
        toPanel();
    }

    async function handleSubmit() {
        if (soundSrc == undefined) {
            setResponse("Sound File missing");
            return;
        }

        if (title.current == "") {
            setResponse("Title missing");
            return;
        }


        const resp = await invoke("create_sound", {
                soundSrc: soundSrc.split("\\").at(-1),
                iconSrc: iconSrc == undefined ? 
                    "none" : iconSrc.split("\\").at(-1),
                title: title.current,
                cuts: cuts.map((v) => v*soundLength),
                volume: volume,
            }
        );

        if (resp == null) {
            toPanel();
            invoke("clear_temp");
        } else {
            setResponse(resp);
        }
            
    }


    return (
        <div className="background">
            <div className="form">
                <span className="title">Enter a new Sound</span>

                <div className="cut-config">
                    <button className="play" onClick={() => {
                        if (sound.current) {
                            if (sound.current.playing()) {
                                sound.current.stop();
                                if (sound.current._stopTimeout) clearTimeout(sound.current._stopTimeout);
                            } else {
                                const start = cuts[0] * soundLength;
                                const end = cuts[1] * soundLength;

                                sound.current.seek(start);
                                sound.current.play();

                                if (sound.current._stopTimeout) clearTimeout(sound.current._stopTimeout);

                                const duration = (end - start) * 1000;
                                sound.current._stopTimeout = setTimeout(() => {
                                    sound.current.stop();
                                }, duration);
                            }
                        }
                    }}>
        				<svg viewBox="-50 -50 100 100" >
                            <path strokeLinecap="round" stroke="var(--text)" 
                                fill="transparent" strokeWidth="3.5" 
                                d="M 20 0 L -10 20 L -10 -20 z "/>
                        </svg>
                    </button>
                    <button className="upload" onClick={async () => {
                            const fileSrc = await copyFile("Sound", SOUND_EXTENSIONS);
                            if (fileSrc) setSoundSrc(fileSrc);
                        }}>
                        <svg viewBox="-50 -50 100 100">
                            <path stroke="var(--text)" fill="transparent" strokeWidth="3.5" d="
                                M 0 10 L 0 -30 M -10 -20 L 0 -30 L 10 -20"/>
                            <path stroke="var(--text-muted)" fill="transparent" strokeWidth="3.5" d="
                                M -12 0 A 25 12 0 1 0 12 0"/>
                        </svg>
                    </button>
                    <div className="cut">
                    {
                        soundWave.length == 0 ? (
                            <span className="wait-file">Upload a Sound file</span>
                        ) : (
                            <Wave
                                soundRef={sound}
                                cuts={cuts} 
                                waveData={soundWave}
                                playing={isPlaying}
                                soundLength={soundLength}
                                trackPos={trackPos}
                                />
                        )
                    }
                    </div>
                </div>

                {
                    soundLength != undefined && (<div className="cut-input-container">
                        <div className="bound-low">
                            <span className="bound-title">Lower Bound</span>
                            <input className="bound cut-low" type="text" defaultValue={0}
                                onChange={(e) => {
                                        const value = clamp(
                                            parseFloat(e.target.value / soundLength), 0, 1
                                        );
                                        setCuts(prev => [value, prev[1]]);
                                    }
                                }>
                            </input>
                        </div>

                        <div className="bound-high">
                            <span className="bound-title">Higher Bound</span>
                            <input className="bound cut-high" type="text" defaultValue={soundLength} 
                                onChange={(e) => {
                                        const value = clamp(
                                            parseFloat(e.target.value / soundLength), 0, 1
                                        );
                                        setCuts(prev => [prev[0], value]);
                                    }
                                }>
                            </input>
                        </div>
                    </div>)
                }
                
                <input className="title" type="text" placeholder="Title" 
                    onChange={(e) => title.current = e.target.value}></input>
                <input onClick={async () => {
                        const fileSrc = await copyFile("Icon", ICON_EXTENSIONS);
                        if (fileSrc) setIconSrc(fileSrc);
                    }}
                    className="title" type="text" placeholder="Icon Route" readOnly
                        value={iconSrc ? iconSrc.split("\\").at(-1) : ""} ></input>

                <span className="volume">Volume</span>
                <input 
                    min={0}
                    max={1000}
                    defaultValue={1000}
                    type="range"
                    disabled={soundWave.length == 0}
                    onChange={handleSlider}
                    ></input>
                
                <div className="button-container">
                    <button className="cancel" onClick={handleCancel}>Cancel</button>
                    <button className="submit" onClick={handleSubmit}>Submit</button>
                </div>
                <span className="response">{response}</span>
            </div>
        </div>
    )
}