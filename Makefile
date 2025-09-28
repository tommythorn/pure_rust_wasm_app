run:
	wasm-pack build --target web --out-dir pkg
	(http-server .)&
	open 'http://127.0.0.1:7878/bootstrap_html.html'
