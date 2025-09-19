#!/usr/bin/env bash
set -xe

./build.sh
./yuv4mpeg2 render
# ffmpeg -y -i output.y4m -f f32le -ar 48.0k -ac 1 -i output.pcm -map 0:v:0 -map 1:a:0 output.mp4
ffmpeg -y -i output.y4m -f f32le -ar 48.0k -ac 1 -i output.pcm -c:v rawvideo -c:a pcm_f32le output.avi
