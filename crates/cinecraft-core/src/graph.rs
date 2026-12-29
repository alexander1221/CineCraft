//! Структурная проверка без изменения кандидата. Алгоритм и границы
//! описаны в specs/002-scene-core/data-model.md, «Проверка кандидата».

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Group,
    Cube,
}

/// Заимствованная структурная часть узла без позы.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node<'a> {
    pub id: &'a str,
    pub kind: Kind,
    pub parent_id: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphError {
    InvalidId,
    InvalidParent,
    InvalidCount,
}

fn validate_id(id: &str) -> Result<(), GraphError> {
    if id.trim().is_empty() {
        return Err(GraphError::InvalidId);
    }
    Ok(())
}

/// Только синтаксис при создании. Резерв экземпляра проверяет app.
pub fn validate_new_id(id: &str) -> Result<(), GraphError> {
    if id.len() > 128 {
        return Err(GraphError::InvalidId);
    }
    validate_id(id)
}

/// Производные позиции действуют только для исходного порядка записей.
#[derive(Debug)]
pub struct Graph<'a> {
    indices: HashMap<&'a str, usize>,
    order: Vec<usize>,
}

impl<'a> Graph<'a> {
    /// Проверяет весь лес, включая компоненты без корней. Камера занимает
    /// одно место в документе и не участвует в обходе.
    pub fn build(camera_id: &str, nodes: &'a [Node<'a>]) -> Result<Self, GraphError> {
        if nodes.len() >= 128
            || !(1..=16).contains(&nodes.iter().filter(|n| n.kind == Kind::Cube).count())
        {
            return Err(GraphError::InvalidCount);
        }
        validate_id(camera_id)?;
        let mut indices = HashMap::with_capacity(nodes.len());
        for (i, node) in nodes.iter().enumerate() {
            validate_id(node.id)?;
            if node.id == camera_id || indices.insert(node.id, i).is_some() {
                return Err(GraphError::InvalidId);
            }
        }

        let mut children = vec![Vec::new(); nodes.len()];
        let mut order = Vec::with_capacity(nodes.len());
        for (i, node) in nodes.iter().enumerate() {
            if let Some(id) = node.parent_id {
                let &parent = indices.get(id).ok_or(GraphError::InvalidParent)?;
                if parent == i || nodes[parent].kind != Kind::Group {
                    return Err(GraphError::InvalidParent);
                }
                children[parent].push(i);
            } else {
                order.push(i);
            }
        }

        // Очередь одновременно хранит результат. Каждый слой добавляет ровно
        // один уровень глубины, у каждого ребёнка единственный источник.
        let mut start = 0;
        for _ in 0..16 {
            let end = order.len();
            if start == end {
                break;
            }
            for pos in start..end {
                let parent = order[pos];
                order.extend_from_slice(&children[parent]);
            }
            start = end;
        }
        // Необработанные узлы принадлежат циклу, зависят от него или глубже 16.
        if start != nodes.len() {
            return Err(GraphError::InvalidParent);
        }
        Ok(Self { indices, order })
    }

    /// Позиция пространственного узла по точному ID.
    pub fn index(&self, id: &str) -> Option<usize> {
        self.indices.get(id).copied()
    }

    /// Позиции узлов в порядке от родителей к детям.
    pub fn order(&self) -> &[usize] {
        &self.order
    }
}
