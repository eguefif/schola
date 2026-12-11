defmodule PhxScholaWeb.StudentLive.Show do
  use PhxScholaWeb, :live_view

  alias PhxSchola.Students

  @impl true
  def render(assigns) do
    ~H"""
    <Layouts.app flash={@flash}>
      <.header>
        {@student.first_name} {@student.last_name}
        <:actions>
          <.button navigate={~p"/students"}>
            <.icon name="hero-arrow-left" />
          </.button>
          <.button variant="primary" navigate={~p"/students/#{@student}/edit?return_to=show"}>
            <.icon name="hero-pencil-square" /> Edit student
          </.button>
        </:actions>
      </.header>

      <.list>
        <:item title="First name">{@student.first_name}</:item>
        <:item title="Last name">{@student.last_name}</:item>
        <:item title="Birthdate">{@student.birthdate}</:item>
        <:item title="Info">
          <p class="whitespace-pre-wrap">{@student.info}</p>
        </:item>
      </.list>
    </Layouts.app>
    """
  end

  @impl true
  def mount(%{"id" => id}, _session, socket) do
    {:ok,
     socket
     |> assign(:page_title, "Show Student")
     |> assign(:student, Students.get_student!(id))}
  end
end
