# Button Panel

I made a Button Panel using Tauri with React, also I used [ffmpeg](https://www.gyan.dev/ffmpeg/builds/) (the .exe should go in src-tauri/ffmpeg but github doesn't let me upload files bigger than 100MB).

## Use it in Discord

For using It in a Discord Call I recommend using [VB-Cable](https://vb-audio.com/Cable/) and [OBS](https://obsproject.com/). Record the Panel audio with **Application Audio Capture** and also your mic. Then enable monitor output and set monitoring device to **CABLE Input (VB-Virtual Cable)** and set the Discord Audio Input to **CABLE Output (VB-Virtual Cable)**.

## To share audios with friends

Go to the app directory, there you'll find the `sounds/` folder. There just share the folder of the audio you want with all its content.