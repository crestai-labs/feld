from http import HTTPStatus
from typing import Any, cast
from urllib.parse import quote

import httpx

from ... import _errors as errors
from ..._client import AuthenticatedClient, Client
from ...exceptions import expect, operational
from ..._models.error import Error
from ..._models.workspace_response import WorkspaceResponse
from ..._types import Response


def _get_kwargs(
    workspace: str,
    from_workspace: str,
    actor_pattern: str,
) -> dict[str, Any]:

    _kwargs: dict[str, Any] = {
        "method": "put",
        "url": "/v1/workspaces/{workspace}/accept-from/{from_workspace}/{actor_pattern}".format(
            workspace=quote(str(workspace), safe=""),
            from_workspace=quote(str(from_workspace), safe=""),
            actor_pattern=quote(str(actor_pattern), safe=""),
        ),
    }

    return _kwargs


def _parse_response(
    *, client: AuthenticatedClient | Client, response: httpx.Response
) -> Error | WorkspaceResponse | None:
    if response.status_code == 200:
        response_200 = WorkspaceResponse.from_dict(response.json())

        return response_200

    if response.status_code == 400:
        response_400 = Error.from_dict(response.json())

        return response_400

    if response.status_code == 401:
        response_401 = Error.from_dict(response.json())

        return response_401

    if response.status_code == 403:
        response_403 = Error.from_dict(response.json())

        return response_403

    if response.status_code == 404:
        response_404 = Error.from_dict(response.json())

        return response_404

    if response.status_code == 500:
        response_500 = Error.from_dict(response.json())

        return response_500

    if client.raise_on_unexpected_status:
        raise errors.UnexpectedStatus(response.status_code, response.content)
    else:
        return None


def _build_response(
    *, client: AuthenticatedClient | Client, response: httpx.Response
) -> Response[Error | WorkspaceResponse]:
    return Response(
        status_code=HTTPStatus(response.status_code),
        content=response.content,
        headers=response.headers,
        parsed=_parse_response(client=client, response=response),
    )


def sync_detailed(
    workspace: str,
    from_workspace: str,
    actor_pattern: str,
    *,
    client: AuthenticatedClient,
) -> Response[Error | WorkspaceResponse]:
    """Accepts Messages from Actors of other Workspaces

     Adds the entry to the Workspace's `acceptFrom`; an entry already present is kept as is.
    A `fromWorkspace` equal to the Workspace, and a parameter that does not match its grammar, get
    `400`.

    Args:
        workspace (str):
        from_workspace (str): A Workspace key or an Actor `name` in which `*` matches any run of
            characters. It also covers Workspaces and Actors created later
        actor_pattern (str): A Workspace key or an Actor `name` in which `*` matches any run of
            characters. It also covers Workspaces and Actors created later

    Raises:
        errors.UnexpectedStatus: If the daemon answers with an undocumented status and Client.raise_on_unexpected_status is True.
        httpx.HTTPError: If the request does not reach an answer.

    Returns:
        Response[Error | WorkspaceResponse]
    """

    kwargs = _get_kwargs(
        workspace=workspace,
        from_workspace=from_workspace,
        actor_pattern=actor_pattern,
    )

    response = client.get_httpx_client().request(
        **kwargs,
    )

    return _build_response(client=client, response=response)


def sync(
    workspace: str,
    from_workspace: str,
    actor_pattern: str,
    *,
    client: AuthenticatedClient,
) -> WorkspaceResponse:
    """Accepts Messages from Actors of other Workspaces

     Adds the entry to the Workspace's `acceptFrom`; an entry already present is kept as is.
    A `fromWorkspace` equal to the Workspace, and a parameter that does not match its grammar, get
    `400`.

    Args:
        workspace (str):
        from_workspace (str): A Workspace key or an Actor `name` in which `*` matches any run of
            characters. It also covers Workspaces and Actors created later
        actor_pattern (str): A Workspace key or an Actor `name` in which `*` matches any run of
            characters. It also covers Workspaces and Actors created later

    Raises:
        FeldRejected: If the daemon answers with an error status.
        FeldOperational: If the request does not reach an answer, or the answer cannot be read.

    Returns:
        WorkspaceResponse
    """

    with operational():
        response = sync_detailed(
            workspace=workspace,
            from_workspace=from_workspace,
            actor_pattern=actor_pattern,
            client=client,
        )
    return cast("WorkspaceResponse", expect(response))


async def asyncio_detailed(
    workspace: str,
    from_workspace: str,
    actor_pattern: str,
    *,
    client: AuthenticatedClient,
) -> Response[Error | WorkspaceResponse]:
    """Accepts Messages from Actors of other Workspaces

     Adds the entry to the Workspace's `acceptFrom`; an entry already present is kept as is.
    A `fromWorkspace` equal to the Workspace, and a parameter that does not match its grammar, get
    `400`.

    Args:
        workspace (str):
        from_workspace (str): A Workspace key or an Actor `name` in which `*` matches any run of
            characters. It also covers Workspaces and Actors created later
        actor_pattern (str): A Workspace key or an Actor `name` in which `*` matches any run of
            characters. It also covers Workspaces and Actors created later

    Raises:
        errors.UnexpectedStatus: If the daemon answers with an undocumented status and Client.raise_on_unexpected_status is True.
        httpx.HTTPError: If the request does not reach an answer.

    Returns:
        Response[Error | WorkspaceResponse]
    """

    kwargs = _get_kwargs(
        workspace=workspace,
        from_workspace=from_workspace,
        actor_pattern=actor_pattern,
    )

    response = await client.get_async_httpx_client().request(**kwargs)

    return _build_response(client=client, response=response)


async def asyncio(
    workspace: str,
    from_workspace: str,
    actor_pattern: str,
    *,
    client: AuthenticatedClient,
) -> WorkspaceResponse:
    """Accepts Messages from Actors of other Workspaces

     Adds the entry to the Workspace's `acceptFrom`; an entry already present is kept as is.
    A `fromWorkspace` equal to the Workspace, and a parameter that does not match its grammar, get
    `400`.

    Args:
        workspace (str):
        from_workspace (str): A Workspace key or an Actor `name` in which `*` matches any run of
            characters. It also covers Workspaces and Actors created later
        actor_pattern (str): A Workspace key or an Actor `name` in which `*` matches any run of
            characters. It also covers Workspaces and Actors created later

    Raises:
        FeldRejected: If the daemon answers with an error status.
        FeldOperational: If the request does not reach an answer, or the answer cannot be read.

    Returns:
        WorkspaceResponse
    """

    with operational():
        response = await asyncio_detailed(
            workspace=workspace,
            from_workspace=from_workspace,
            actor_pattern=actor_pattern,
            client=client,
        )
    return cast("WorkspaceResponse", expect(response))
