# blasto:elevenlabs

Call ElevenLabs from a Blasto program.

Example: `textToSpeech("123", "{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## textToSpeech

`textToSpeech(id: string, json: string): string`

Turn text into speech with ElevenLabs and return the audio as base64.

Example: `textToSpeech("123", "{}")`

## listVoices

`listVoices(): string`

List voices on ElevenLabs and return the reply as text.

Example: `listVoices()`

## getVoice

`getVoice(id: string): string`

Read voice on ElevenLabs and return the reply as text.

Example: `getVoice("123")`
