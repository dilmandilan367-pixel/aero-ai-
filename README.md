# AERO AI

AERO AI 0.2 introduces an animated midnight landscape, a guided setup experience, an updated floating pill, and tabbed preferences. Motion respects the operating system’s reduced-motion setting.

A floating, local-first AI workspace for TokenRouter. Built with React, TypeScript, Vite and Tauri.

## Getting started

Install Node.js 20+ and run `npm install`, then `npm run dev`. Open the local URL printed by Vite. In Settings, enter a TokenRouter key and discover models. Alternatively copy `.env.example` to `.env` and set TOKENROUTER_API_KEY in your shell before starting the server.

For a production web build run `npm run build` and `npm start`. The server binds to loopback on port 4173 by default. Set PORT to change it. Do not expose this local proxy to the public internet.

## Features

- Floating web pill, keyboard shortcut Ctrl+Space, responsive chat and themes
- Streaming chat, model discovery, Markdown and tables
- Local conversation history, search, pin, rename, delete and export
- Text and image attachments, subject to model support
- Browser speech recognition and synthesis where supported, Alt+V for voice
- Session-only API key entry or server environment credentials

## Desktop

Install Rust and the Tauri Windows prerequisites, then run `npm run desktop -- dev`. Run `npm run desktop -- build` to create installers. The desktop shell connects to TokenRouter through a native Rust proxy. Click the always-on-top pill to expand it into a floating chat window. Use the close control to collapse it.

## Architecture

The UI lives in src/. server/api.mjs provides the local TokenRouter proxy and streams upstream responses. server/index.mjs serves the production web build. The Tauri shell is in src-tauri/. Conversations currently use browser localStorage. Session keys are held in React memory and forwarded only to the local proxy. Never commit keys.

## Screenshots

Run the web app to view the workspace and floating pill. Screenshots can be added to docs/ when preparing a release.

## API

See https://www.tokenrouter.io/docs/chat-completions for the documented bearer authentication and streaming format. Model availability and modality support depend on your account.

## Verification

Run `npm test` and `npm run build`.
