from __future__ import annotations

from collections.abc import Mapping
from typing import Any, Self, TypeVar

from attrs import define as _attrs_define
from attrs import field as _attrs_field

T = TypeVar("T", bound="WorkspaceAcceptFrom")


@_attrs_define
class WorkspaceAcceptFrom:
    """
    Attributes:
        workspace (str): A Workspace key or an Actor `name` in which `*` matches any run of characters. It also covers
            Workspaces and Actors created later
        actor (str): A Workspace key or an Actor `name` in which `*` matches any run of characters. It also covers
            Workspaces and Actors created later
    """

    workspace: str
    actor: str
    additional_properties: dict[str, Any] = _attrs_field(init=False, factory=dict)

    def to_dict(self) -> dict[str, Any]:
        workspace = self.workspace

        actor = self.actor

        field_dict: dict[str, Any] = {}
        field_dict.update(self.additional_properties)
        field_dict.update(
            {
                "workspace": workspace,
                "actor": actor,
            }
        )

        return field_dict

    @classmethod
    def from_dict(cls, src_dict: Mapping[str, Any]) -> Self:
        d = dict(src_dict)
        workspace = d.pop("workspace")

        actor = d.pop("actor")

        workspace_accept_from = cls(
            workspace=workspace,
            actor=actor,
        )

        workspace_accept_from.additional_properties = d
        return workspace_accept_from

    @property
    def additional_keys(self) -> list[str]:
        return list(self.additional_properties.keys())

    def __getitem__(self, key: str) -> Any:
        return self.additional_properties[key]

    def __setitem__(self, key: str, value: Any) -> None:
        self.additional_properties[key] = value

    def __delitem__(self, key: str) -> None:
        del self.additional_properties[key]

    def __contains__(self, key: str) -> bool:
        return key in self.additional_properties
