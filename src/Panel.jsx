import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./css/Panel.css"

import { Howl } from "howler";
import { resourceDir } from "@tauri-apps/api/path";
import { readFile } from "@tauri-apps/plugin-fs";

function Cell({ imgSrc, title, soundSrc, volume }) {
	const [newImgSrc, setNewImgSrc] = useState(undefined);

	useEffect(() => {
		async function readImg() {
			if (imgSrc == "none") return;

			const data = await readFile(imgSrc);
			const blob = new Blob([data], { type: 'image/jpg' });
			const imageUrl = URL.createObjectURL(blob);
			
			console.log(imageUrl)
			setNewImgSrc(imageUrl);
		}
		readImg();
	}, []);

	async function playSound() {
		await invoke("stop_audio");
		await invoke("play_audio", { soundDir: soundSrc, volume: Math.pow(volume, 3)});
	}

	return (
		<div className="cell" onClick={playSound}>
			{ newImgSrc != undefined && (<img src={newImgSrc}></img>)}
			<span>{title}</span>
		</div>
	)
}

export default function Panel({toNew}) {
	const [cells, setCells] = useState([])

	useEffect(() => {
		RefreshButtons();
	}, []);

	async function RefreshButtons() {
		let response = await invoke("get_sounds");

		const exePath = await resourceDir();

		console.log(response);
		setCells(response.map(s => {
			return {
				...s,
				sound_file: `${exePath}\\sounds\\${s["parent_folder"]}\\${s["sound_file"]}`,
				icon_file: s["icon_file"] == "none" ? "none" :
					`${exePath}\\sounds\\${s["parent_folder"]}\\${s["icon_file"]}`
			}
		}));
	}

	return (
		<div className="background">
			<div className="grid">
				{
					cells.map((c, i) => {
						return (
							<Cell
								imgSrc  ={c["icon_file"]}
								title   ={c["title"]}
								soundSrc={c["sound_file"]}
								volume  ={c["volume"]}
							/>
						)
					})
				}
				<div className="button-container">
					<button onClick={RefreshButtons}>
						<svg viewBox="-50 -50 100 100" transform="scale(.8)">
							<path strokeLinecap="round" stroke="var(--text)" fill="transparent" strokeWidth="5" 
								d="M -20 -30 L 0 -30 A 30 30 0 1 1 -30 0 "/>
							<path strokeLinecap="round" stroke="var(--text)" fill="transparent" strokeWidth="5" 
								d="M -10 -20 L -20 -30 L -10 -40"/>
						</svg>
					</button>
					<button onClick={() => invoke("stop_audio")}>
						<svg viewBox="-50 -50 100 100" transform="scale(.8)">
							<path strokeLinecap="round" stroke="var(--text)" fill="transparent" strokeWidth="5" 
								d="M -28 -28 L 28 -28 L 28 28 L -28 28 Z "/>
						</svg>
					</button>
					<button className="new-sound" onClick={toNew}>
							<svg viewBox="-100 -50 200 100" transform="scale(.8)">
								<path strokeLinecap="round" stroke="var(--text)" strokeWidth={5} 
									d="M -25 0 H 25 M 0 -25 V 25"
									/>
								<circle stroke="var(--text-muted)" fill="transparent" strokeWidth="5" r="42"/>
							</svg>
					</button>
				</div>	
			</div>
		</div>
	)
}