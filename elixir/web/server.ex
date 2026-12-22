defmodule Noka.Guard do
  @moduledoc "Reject unexpected browser origins before reading request bodies."
  import Plug.Conn
  def init(opts), do: opts

  def call(conn, _) do
    expected_port = Application.get_env(:noka, :port, 4142)

    if conn.host == "127.0.0.1" and conn.port == expected_port and
         get_req_header(conn, "origin") in [[], ["http://127.0.0.1:#{expected_port}"]] and
         get_req_header(conn, "sec-fetch-site") in [[], ["none"], ["same-origin"]] do
      fetch_query_params(conn)
    else
      conn |> send_resp(403, "E_DENIED") |> halt()
    end
  end
end

defmodule Noka.Layout do
  @moduledoc "Local assets only."
  use Phoenix.Component

  def root(assigns) do
    ~H"""
    <!doctype html>
    <html lang="en">
    <head>
    <meta charset="utf-8"/>
    <meta name="viewport" content="width=device-width,initial-scale=1"/>
    <meta name="csrf-token" content={Plug.CSRFProtection.get_csrf_token()}/>
    <title>Noka · synthetic review</title>
    <link rel="stylesheet" href="/assets/tokens.css"/>
    <script defer src="/assets/phoenix.min.js"></script>
    <script defer src="/assets/phoenix_live_view.min.js"></script>
    <script defer src="/assets/connect.js"></script>
    </head>
    <body>{@inner_content}</body>
    </html>
    """
  end
end

defmodule Noka.Router do
  @moduledoc "Demonstration and optional interactive Studio routes."
  use Phoenix.Router
  import Phoenix.LiveView.Router

  pipeline :browser do
    plug(:accepts, ["html"])
    plug(:fetch_session)
    plug(:fetch_live_flash)
    plug(:put_root_layout, html: {Noka.Layout, :root})
    plug(:protect_from_forgery)

    plug(:put_secure_browser_headers, %{
      "content-security-policy" =>
        "default-src 'self'; connect-src 'self' ws://127.0.0.1:4142; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"
    })
  end

  scope "/" do
    pipe_through(:browser)
    live("/", Noka.ReviewLive)

    if System.get_env("NOKA_INDUSTRIAL") != "1" and System.get_env("NOKA_STUDIO") != "0" do
      live("/studio", Noka.StudioLive)
    end
  end
end

defmodule Noka.ErrorHTML do
  @moduledoc "Return only the HTTP status message for endpoint errors."
  def render(template, _assigns), do: Phoenix.Controller.status_message_from_template(template)
end

defmodule Noka.Endpoint do
  @moduledoc "Loopback endpoint for synthetic records."
  use Phoenix.Endpoint, otp_app: :noka

  @session [
    store: :cookie,
    key: "_noka",
    signing_salt: "NokaSession",
    same_site: "Strict",
    http_only: true
  ]
  socket("/live", Phoenix.LiveView.Socket,
    websocket: [connect_info: [session: @session]],
    longpoll: false
  )

  plug(Noka.Guard)
  plug(Plug.Head)
  plug(Plug.Static, at: "/assets", from: {:phoenix, "priv/static"}, only: ~w(phoenix.min.js))

  plug(Plug.Static,
    at: "/assets",
    from: {:phoenix_live_view, "priv/static"},
    only: ~w(phoenix_live_view.min.js)
  )

  plug(Plug.Static, at: "/assets", from: :noka, only: ~w(connect.js tokens.css))
  plug(Plug.Session, @session)
  plug(Noka.Router)
end

defmodule Noka.Server do
  @moduledoc "Supervise PubSub, bounded session owners and the Phoenix endpoint."
  def start(opts \\ []) do
    port = Keyword.get(opts, :port, 4142)
    Application.put_env(:noka, :port, port)
    Application.put_env(:phoenix, :filter_parameters, ["filter", "_csrf_token"])

    Application.put_env(:noka, Noka.Endpoint,
      adapter: Bandit.PhoenixAdapter,
      render_errors: [formats: [html: Noka.ErrorHTML], layout: false],
      server: true,
      http: [ip: {127, 0, 0, 1}, port: port],
      url: [host: "127.0.0.1", port: port],
      check_origin: ["http://127.0.0.1:#{port}"],
      pubsub_server: Noka.PubSub,
      secret_key_base: Base.encode64(:crypto.strong_rand_bytes(64)),
      live_view: [signing_salt: "NokaLiveView"]
    )

    Supervisor.start_link(
      [
        {Phoenix.PubSub, name: Noka.PubSub},
        {Noka.Sessions, name: Noka.StudioSessions, limit: 64},
        Noka.Endpoint
      ],
      strategy: :one_for_one
    )
  end
end
