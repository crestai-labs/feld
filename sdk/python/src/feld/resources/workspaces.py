"""Workspaces: `/v1/workspaces` and what is under `/v1/workspaces/{workspace}` but its Actors."""

from __future__ import annotations

from .._api.workspace import (
    allow_workspace_from,
    create_workspace,
    delete_workspace,
    deny_workspace_from,
    get_workspace,
    list_workspaces,
)
from .._models import CreateWorkspaceBody
from .._resource import Resource, sent
from ..models import Workspace


class Workspaces(Resource):
    def list(self, *, include_deleted: bool | None = None) -> list[Workspace]:
        """The Workspaces, with the deleted ones when `include_deleted`."""
        return list_workspaces.sync(
            client=self._api, include_deleted=sent(include_deleted)
        ).workspaces

    def get(self, workspace: str) -> Workspace:
        return get_workspace.sync(workspace, client=self._api).workspace

    def create(self, *, key: str) -> Workspace:
        return create_workspace.sync(
            client=self._api, body=CreateWorkspaceBody(key=key)
        ).workspace

    def delete(self, workspace: str) -> Workspace:
        """Soft-deletes the Workspace."""
        return delete_workspace.sync(workspace, client=self._api).workspace

    def allow_from(
        self, workspace: str, from_workspace: str, actor_pattern: str
    ) -> Workspace:
        """Accepts Messages to the Workspace from the Actors of other Workspaces that match;
        `*` in either pattern matches any run of characters."""
        return allow_workspace_from.sync(
            workspace, from_workspace, actor_pattern, client=self._api
        ).workspace

    def deny_from(
        self, workspace: str, from_workspace: str, actor_pattern: str
    ) -> Workspace:
        """Removes the entry that `allow_from` added; an absent one leaves the Workspace as
        it is."""
        return deny_workspace_from.sync(
            workspace, from_workspace, actor_pattern, client=self._api
        ).workspace
