defmodule PhxScholaWeb.PageController do
  use PhxScholaWeb, :controller

  def home(conn, _params) do
    render(conn, :home)
  end
end
